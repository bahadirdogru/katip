//! BERT gövdesi ve iki başlığı: GECTurk dizi etiketleyicisi (kelime başına 26
//! sınıf) ve BERTurk maskeli dil modeli (boşluğa gelecek parçanın olasılığı).
//! Yalnızca çıkarım yapılır. GECTurk ağırlıkları özgün PyTorch dosyasından,
//! BERTurk'ünkiler safetensors dosyasından okunur; iki okuyucu da yalnızca
//! tensörleri alır, dosyadaki kodu çalıştırmaz.

use std::path::Path;

use candle_core::{DType, Device, Result, Tensor, D};
use candle_nn::{embedding, layer_norm, linear, Embedding, LayerNorm, Linear, Module, VarBuilder};

const DAGARCIK: usize = 32_000;
const GENISLIK: usize = 768;
const ARA: usize = 3072;
const KATMAN: usize = 12;
const BAS: usize = 12;
pub const EN_COK_PARCA: usize = 512;
pub const SINIF: usize = 26;

struct Katman {
    sorgu: Linear,
    anahtar: Linear,
    deger: Linear,
    cikis: Linear,
    norm1: LayerNorm,
    ara: Linear,
    ara_cikis: Linear,
    norm2: LayerNorm,
}

impl Katman {
    fn yukle(vb: VarBuilder) -> Result<Self> {
        let a = vb.pp("attention");
        Ok(Self {
            sorgu: linear(GENISLIK, GENISLIK, a.pp("self.query"))?,
            anahtar: linear(GENISLIK, GENISLIK, a.pp("self.key"))?,
            deger: linear(GENISLIK, GENISLIK, a.pp("self.value"))?,
            cikis: linear(GENISLIK, GENISLIK, a.pp("output.dense"))?,
            norm1: layer_norm(GENISLIK, 1e-12, a.pp("output.LayerNorm"))?,
            ara: linear(GENISLIK, ARA, vb.pp("intermediate.dense"))?,
            ara_cikis: linear(ARA, GENISLIK, vb.pp("output.dense"))?,
            norm2: layer_norm(GENISLIK, 1e-12, vb.pp("output.LayerNorm"))?,
        })
    }

    fn ileri(&self, x: &Tensor) -> Result<Tensor> {
        let (b, n, _) = x.dims3()?;
        let bol = |t: Tensor| {
            t.reshape((b, n, BAS, GENISLIK / BAS))?
                .transpose(1, 2)?
                .contiguous()
        };
        let q = bol(self.sorgu.forward(x)?)?;
        let k = bol(self.anahtar.forward(x)?)?;
        let v = bol(self.deger.forward(x)?)?;
        let puan =
            (q.matmul(&k.transpose(2, 3)?.contiguous()?)? / ((GENISLIK / BAS) as f64).sqrt())?;
        let dikkat = candle_nn::ops::softmax_last_dim(&puan)?
            .matmul(&v)?
            .transpose(1, 2)?
            .reshape((b, n, GENISLIK))?;
        let x = self.norm1.forward(&(x + self.cikis.forward(&dikkat)?)?)?;
        let ara = self.ara_cikis.forward(&self.ara.forward(&x)?.gelu_erf()?)?;
        self.norm2.forward(&(x + ara)?)
    }
}

/// Gömme katmanı ve 12 kodlayıcı katman (iki model de BERTurk dağarcığını kullanır).
struct Govde {
    kelime: Embedding,
    konum: Embedding,
    tur: Embedding,
    norm: LayerNorm,
    katmanlar: Vec<Katman>,
}

impl Govde {
    fn yukle(vb: VarBuilder) -> Result<Self> {
        let g = vb.pp("embeddings");
        Ok(Self {
            kelime: embedding(DAGARCIK, GENISLIK, g.pp("word_embeddings"))?,
            konum: embedding(EN_COK_PARCA, GENISLIK, g.pp("position_embeddings"))?,
            tur: embedding(2, GENISLIK, g.pp("token_type_embeddings"))?,
            norm: layer_norm(GENISLIK, 1e-12, g.pp("LayerNorm"))?,
            katmanlar: (0..KATMAN)
                .map(|i| Katman::yukle(vb.pp(format!("encoder.layer.{i}"))))
                .collect::<Result<_>>()?,
        })
    }

    /// Parça başına son katman gizli durumları (n, GENISLIK).
    fn ileri(&self, parcalar: &[u32]) -> Result<Tensor> {
        let n = parcalar.len();
        let kimlik = Tensor::from_slice(parcalar, (1, n), &Device::Cpu)?;
        let konum = Tensor::arange(0u32, n as u32, &Device::Cpu)?.unsqueeze(0)?;
        let mut x = (self.kelime.forward(&kimlik)?
            + self.konum.forward(&konum)?
            + self.tur.forward(&kimlik.zeros_like()?)?)?;
        x = self.norm.forward(&x)?;
        for k in &self.katmanlar {
            x = k.ileri(&x)?;
        }
        x.squeeze(0)
    }
}

/// GECTurk dizi etiketleyicisi.
pub struct Model {
    govde: Govde,
    cikis: Linear,
}

impl Model {
    pub fn yukle(dosya: &Path) -> Result<Self> {
        let vb = VarBuilder::from_pth(dosya, DType::F32, &Device::Cpu)?;
        Ok(Self {
            govde: Govde::yukle(vb.pp("bert"))?,
            cikis: linear(GENISLIK, SINIF, vb.pp("classifier"))?,
        })
    }

    /// Parça başına sınıf olasılıkları.
    pub fn olasiliklar(&self, parcalar: &[u32]) -> Result<Vec<Vec<f32>>> {
        let x = self.govde.ileri(parcalar)?;
        candle_nn::ops::softmax(&self.cikis.forward(&x)?, D::Minus1)?.to_vec2()
    }
}

/// BERTurk maskeli dil modeli.
pub struct Mlm {
    govde: Govde,
    donusum: Linear,
    donusum_norm: LayerNorm,
    /// Çözücü, kelime gömmeleriyle ortaktır (devrik hâli saklanır).
    cozucu: Tensor,
    sapma: Tensor,
}

impl Mlm {
    pub fn yukle(dosya: &Path) -> Result<Self> {
        let tensorler = candle_core::safetensors::load(dosya, &Device::Cpu)?;
        let vb = VarBuilder::from_tensors(tensorler, DType::F32, &Device::Cpu);
        let govde = Govde::yukle(vb.pp("bert"))?;
        let t = vb.pp("cls.predictions.transform");
        Ok(Self {
            cozucu: govde.kelime.embeddings().t()?.contiguous()?,
            govde,
            donusum: linear(GENISLIK, GENISLIK, t.pp("dense"))?,
            donusum_norm: layer_norm(GENISLIK, 1e-12, t.pp("LayerNorm"))?,
            sapma: vb.get(DAGARCIK, "cls.predictions.bias")?,
        })
    }

    /// `konumlar`daki her parça için dağarcık üzerindeki log olasılıklar.
    pub fn log_olasiliklar(&self, parcalar: &[u32], konumlar: &[usize]) -> Result<Vec<Vec<f32>>> {
        let x = self.govde.ileri(parcalar)?;
        let secim = Tensor::from_vec(
            konumlar.iter().map(|&k| k as u32).collect::<Vec<_>>(),
            konumlar.len(),
            &Device::Cpu,
        )?;
        let h = x.index_select(&secim, 0)?;
        let h = self
            .donusum_norm
            .forward(&self.donusum.forward(&h)?.gelu_erf()?)?;
        let l = h.matmul(&self.cozucu)?.broadcast_add(&self.sapma)?;
        candle_nn::ops::log_softmax(&l, D::Minus1)?.to_vec2()
    }
}
