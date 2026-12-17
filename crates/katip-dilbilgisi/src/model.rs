//! GECTurk dizi etiketleyicisi: BERT gövdesi + kelime başına 26 sınıflı çıkış.
//! Yalnızca çıkarım yapılır; ağırlıklar özgün PyTorch dosyasından okunur
//! (candle'ın okuyucusu yalnızca tensörleri alır, dosyadaki kodu çalıştırmaz).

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

pub struct Model {
    kelime: Embedding,
    konum: Embedding,
    tur: Embedding,
    norm: LayerNorm,
    katmanlar: Vec<Katman>,
    cikis: Linear,
}

impl Model {
    pub fn yukle(dosya: &Path) -> Result<Self> {
        let vb = VarBuilder::from_pth(dosya, DType::F32, &Device::Cpu)?;
        let g = vb.pp("bert.embeddings");
        Ok(Self {
            kelime: embedding(DAGARCIK, GENISLIK, g.pp("word_embeddings"))?,
            konum: embedding(EN_COK_PARCA, GENISLIK, g.pp("position_embeddings"))?,
            tur: embedding(2, GENISLIK, g.pp("token_type_embeddings"))?,
            norm: layer_norm(GENISLIK, 1e-12, g.pp("LayerNorm"))?,
            katmanlar: (0..KATMAN)
                .map(|i| Katman::yukle(vb.pp(format!("bert.encoder.layer.{i}"))))
                .collect::<Result<_>>()?,
            cikis: linear(GENISLIK, SINIF, vb.pp("classifier"))?,
        })
    }

    /// Parça başına sınıf olasılıkları.
    pub fn olasiliklar(&self, parcalar: &[u32]) -> Result<Vec<Vec<f32>>> {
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
        candle_nn::ops::softmax(&self.cikis.forward(&x)?, D::Minus1)?
            .squeeze(0)?
            .to_vec2()
    }
}
