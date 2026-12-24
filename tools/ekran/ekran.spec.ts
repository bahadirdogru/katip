// Sitenin ekran görüntülerini (docs/ekran, 1280x800) gerçek uygulamadan alır.
//
// İki ayrı çalıştırma gerekir:
//   1) Küçük modellerin kurulu olduğu veri diziniyle (09 dışındaki bütün görüntüler):
//        KATIP_E2E_VERI=<dizin> npm run ekran
//   2) Boş veri diziniyle, yalnızca ilk açılış penceresi (09-ilk-acilis.png):
//        npm run ekran
//
// Uygulama `npm run test:derle` ile derlenmiş olmalıdır. Sohbet modeli (LLM) gerekmez:
// 01-duzeltme.png için sunucu durumu ve düzeltme yanıtı bu betikte taklit edilir; karttaki
// öneri elle yazılmış bir örnektir. `KATIP_EKRAN_CIKTI` verilirse görüntüler oraya yazılır.
import { mkdirSync } from "node:fs";
import { join, resolve } from "node:path";
import {
  DEPO,
  expect,
  mdHtml,
  test,
  type Uygulama,
} from "../../testler/arayuz/duzenek";

const CIKTI = process.env.KATIP_EKRAN_CIKTI
  ? resolve(process.env.KATIP_EKRAN_CIKTI)
  : join(DEPO, "docs", "ekran");
const MODELLI = !!process.env.KATIP_E2E_VERI;
mkdirSync(CIKTI, { recursive: true });

// --- Örnek metinler -----------------------------------------------------------------------

const KIYI =
  "<h1>Kıyıdaki Ev</h1>" +
  "<p>Sabah erkenden uyandım ve pencereden denize baktım. Herkes daha uyuyordu, sokaklar " +
  "bomboştu. Annem mutfakta kahvaltı hazırlıyordu; ben ise bahçeye çıkıp çiçekleri suladım. " +
  "Dedem bu bahçeye yıllarca emek vermişti.</p>" +
  "<p>Öğleyin kıyıya gitmek istedik ama uyku gözlerimizden akıyordu.</p>" +
  "<p>Öğleden sonra eski kitaplarımızdan birine göz attım. Gözlerime inanamadım: sayfaların " +
  "arasında dedemin yazdığı bir mektup vardı. Mektubu okudukça gözlerim doldu.</p>" +
  "<p>Dedem mektubunda bu evden, evin bahçesinden ve bahçedeki çiçeklerden söz ediyordu; " +
  "mektubun sonunda gözlerimi kapadım ve o evi düşündüm.</p>";

// Deyimler, az bilinen kelimeler ve üslup bölümleri aynı kareye sığsın diye kısa metin.
const USLUP =
  "<h1>Kıyıdaki Ev</h1>" +
  "<h2>Sabah</h2>" +
  "<p>Sabah erkenden uyandım ve pencereden denize baktım. Herkes daha uyuyordu, sokaklar " +
  "bomboştu. Annem mutfakta kahvaltı hazırlıyordu; ben ise bahçeye çıkıp çiçekleri suladım. " +
  "Bahçenin köşesindeki ihtiyar çınar, esintide hışırdıyordu.</p>" +
  "<h2>Mektup</h2>" +
  "<p>Öğleden sonra eski kitaplarımızdan birine göz attım. Gözlerime inanamadım: sayfaların " +
  "arasında dedemin yazdığı bir mektup vardı. Mektubu okudukça gözlerim doldu. Dedem " +
  "mektubunda bu evden, evin bahçesinden ve o günlerin ferahlığından söz ediyordu. Kapı " +
  "açıldı, mektup elimden alındı.</p>";

const YAZIM =
  "<h1>Kıyıdaki Ev</h1>" +
  "<p>Sabah erkenden uyandım ve pencereden denize baktım. Herkez daha uyuyordu, sokaklar " +
  "bomboştu. Annem mutfakta kahvaltı hazırlıyordu; ben ise bahçeye çıkıp çiçekleri suladım.</p>" +
  "<p>Öğleden sonra eski kitaplarımızdan birine göz attım. Önce yalnış gördüğümü sandım: " +
  "sayfaların arasında dedemin yazdığı bir mektup vardı.</p>";

const DILBILGISI =
  "<h1>Kıyıdaki Ev</h1>" +
  "<p>Sabah erkenden uyandım ve pencereden denize baktım. Bende onlarla gitmek istiyordum ama " +
  "annem teklifimi red etti.</p>" +
  "<p>Öğleden sonra eski kitaplarımızdan birini okudum. “Sende bizimle geliyormusun?” diye " +
  "sordu kardeşim. Gözlerime inanamadım: sayfaların arasında dedemin yazdığı bir mektup vardı.</p>" +
  "<p>Mektubu okudukça gözlerim doldu. Hiç bir şey eskisi gibi değildi.</p>";

const NOKTALAMA =
  "<h1>Kıyıdaki Ev</h1>" +
  "<p>Sabah erkenden uyandım , pencereden denize baktım. Herkes daha uyuyordu.. Sokaklar " +
  "bomboştu.</p>" +
  "<p>Annem mutfakta kahvaltı hazırlıyordu; ve ben bahçeye çıkıp çiçekleri suladım. Pazardan " +
  "şunları almıştık; elma, armut, kiraz.</p>" +
  "<p>Dedem bana döndü,gülümsedi. “Bugün bizimle gelecek misin.” diye sordu.</p>" +
  "<p>Hava güzel olursa; kıyıya ineriz.</p>";

const dipnot = (metin: string) =>
  `<span data-dipnot role="doc-footnote" class="dipnot">${metin}</span>`;
const yabanci = (dil: string, soz: string) =>
  `<span lang="${dil}" class="yabanci">${soz}</span>`;

const DIPNOT =
  "<h1>Kıyıdaki Ev</h1>" +
  "<p>Dedem gençliğinde İstanbul’da bir matbaada çalışmış" +
  dipnot("Matbaa 1952’de Cağaloğlu’nda açılmış, 1978’de kapanmıştır.") +
  ", dizgiyi orada öğrenmişti. Eski harfli kitapları karıştırırken sık sık " +
  yabanci("fr", "déjà vu") +
  " duygusuna kapıldığını söylerdi.</p>" +
  "<p>Mektuplarının sonuna hep aynı sözü yazardı: " +
  yabanci("la", "verba volant, scripta manent") +
  dipnot("Latince: “Söz uçar, yazı kalır.”") +
  ". Babam ise işlerin hep son güne kalmasından, bitmeyen " +
  yabanci("en", "deadline") +
  " telaşından yakınırdı.</p>";

const EDITOR = [
  "# Birinci bölüm",
  "Otobüs meydanda durdu. Ayşe’nin mavi gözleri parladı; köy hiç değişmemişti. Kardeşi Ali " +
    "on iki yaşındaydı. Uzun boylu Ali kapıda bekliyordu. Geldi Ayşe eve. Çantasını yere " +
    "bıraktı, pencereyi açtı. Güzeldi bahçe. Annesi çay demledi ve sofrayı kuruyor. Akşam " +
    "oldu, herkes sofraya oturdu.",
  "# İkinci bölüm",
  "Üç yıl sonra Ayşe geri döndü. Yeşil gözlü Ayşe hiç değişmemişti. Ali on yaşındaydı. Kısa " +
    "boylu Ali bahçeden koştu. Ertesi gün yola çıktılar. O akşam yağmur dindi. Yürüdü Ayşe " +
    "karanlığa doğru. Annesi pencereden baktı ve el sallıyor. Sonra kapıyı kapattı ve",
].join("\n");

// Kişi/yer dizini ve duygu akışı aynı kareye sığsın diye az kişili kısa bir öykü.
const OYKU = [
  "# Kıyıdaki Ev",
  "Halil Bey o yaz Ayvalık’taki eve son kez geldi. Vapurdan iner inmez denizi kokladı; yüzü " +
    "güldü, içi ferahladı.",
  "Kızı Fatma onu iskelede karşıladı. “Hoş geldin baba, seni çok özledik,” dedi Fatma. " +
    "Torunu Ali sevinçle boynuna sarıldı.",
  "Akşam sofrasında İstanbul’dan gelen mektup okundu. Matbaa kapanmıştı; Halil Bey’in kırk " +
    "yıllık emeği bir gecede yok olmuştu. Kimse konuşmadı, herkes önüne baktı.",
  "Gece boyunca uyuyamadı. Pencereden Cunda görünüyordu; yıllar önce ölen karısı Ayşe’yi " +
    "düşündü. İçini derin bir keder kapladı.",
  "Sabah Ali elinde eski bir fotoğrafla koştu. “Dede, bak, bunu sandıkta buldum!” dedi Ali. " +
    "Fotoğrafta Ayşe Hanım, İzmir’deki bahçede gülümsüyordu.",
  "Halil Bey fotoğrafı göğsüne bastırdı ve güldü. O gün hep birlikte kıyıya indiler, denize " +
    "girdiler; akşam güzel bir sofra kurdular. Hepsi çok mutluydu.",
].join("\n");

// 01 için elle yazılmış örnek: özgün paragraf ve "modelin" döndürdüğü düzeltilmiş hâli.
const AI_ASIL =
  "Annem mutfakta kahvaltı hazırlıyordu ben ise bahçeye çıkıp çiçekleri suladım çünkü hava " +
  "çok sıcak olucaktı.";
const AI_DUZELTILMIS =
  "Annem mutfakta kahvaltı hazırlıyordu; ben ise bahçeye çıkıp çiçekleri suladım, çünkü hava " +
  "çok sıcak olacaktı.";
const AI_METIN =
  "<h1>Kıyıdaki Ev</h1>" +
  "<p>Sabah erkenden uyandım ve pencereden denize baktım. Herkes daha uyuyordu, sokaklar " +
  "bomboştu.</p>" +
  `<p>${AI_ASIL}</p>` +
  "<p>Öğleden sonra eski kitaplarımızdan birini okudum. Gözlerime inanamadım: sayfaların " +
  "arasında dedemin yazdığı bir mektup vardı.</p>";

// --- Yardımcılar --------------------------------------------------------------------------

let boyutAyarli = false;

/** Görüntüyü 1280x800 olarak `docs/ekran/<ad>` dosyasına yazar. */
async function cek(uyg: Uygulama, ad: string, fareyiCek = true): Promise<void> {
  const s = uyg.sayfa;
  if (!boyutAyarli) {
    const cdp = await s.context().newCDPSession(s);
    await cdp.send("Emulation.setDeviceMetricsOverride", {
      width: 1280,
      height: 800,
      deviceScaleFactor: 1,
      mobile: false,
    });
    boyutAyarli = true;
  }
  // Üzerinde durulan düğmenin ipucu ya da vurgusu görüntüye girmesin.
  if (fareyiCek) await s.mouse.move(640, 792);
  // Bildirimler (ör. "Örnek metin yüklendi") kaybolsun.
  const bildirim = s.locator("[data-sonner-toast]");
  await expect(bildirim)
    .toHaveCount(0, { timeout: 7000 })
    .catch(() => {});
  // Pencere arkadayken bildirimin süresi işlemez; kalan bildirim elle kapatılır.
  await s.evaluate(() =>
    document
      .querySelectorAll<HTMLElement>("[data-sonner-toast] [data-close-button]")
      .forEach((d) => d.click()),
  );
  await expect(bildirim).toHaveCount(0, { timeout: 10_000 });
  await expect(s.getByText("Katip v0.7.0")).toBeVisible();
  await s.waitForTimeout(600);
  expect(
    await s.evaluate(() => [innerWidth, innerHeight, devicePixelRatio]),
  ).toEqual([1280, 800, 1]);
  await s.screenshot({ path: join(CIKTI, ad) });
}

/** Önceki adımdan kalan öneri kartlarını kaldırır (içerik değişince kartlar silinmez). */
async function onerileriTemizle(uyg: Uygulama): Promise<void> {
  await uyg.aracKur();
  await uyg.kapat();
  await uyg.sekme("Düzeltmeler");
  const panel = uyg.sayfa.getByRole("tabpanel", { name: /Düzeltmeler/ });
  for (const ad of ["Tümünü Reddet", "Tamamlananları Temizle"]) {
    const dugme = panel.getByRole("button", { name: ad });
    if (await dugme.isVisible()) await dugme.click();
  }
  await expect(panel.getByText("Henüz düzeltme yok.")).toBeVisible();
}

/** Editörü doldurur ve belgeyi geçici dizine kaydeder: başlıkta belgenin kendi adı görünür. */
async function belge(uyg: Uygulama, ad: string, html: string): Promise<void> {
  await onerileriTemizle(uyg);
  await uyg.icerik(html);
  await uyg.dosyaYollari(uyg.ciktiYolu(`${ad}.kitap`));
  await uyg.dosyaMenusu(/Farklı kaydet/);
  await expect(uyg.sayfa.getByText(`${ad}.kitap`).first()).toBeVisible();
  await basaDon(uyg);
}

/** Uygulamayla gelen örnek metni (Pembe İncili Kaftan) yükler. */
async function ornek(uyg: Uygulama): Promise<void> {
  await onerileriTemizle(uyg);
  await uyg.onay(true);
  await uyg.dosyaMenusu("Örnek metin");
  await expect(uyg.editor).toContainText("Büyük kubbeli serin Dîvan");
  await basaDon(uyg);
}

/** İmleci belgenin başına alır, metni en üste kaydırır. */
async function basaDon(uyg: Uygulama): Promise<void> {
  await uyg.sayfa.evaluate(() => {
    const el = document.querySelector(".ProseMirror") as HTMLElement & {
      editor: any;
    };
    el.editor.commands.focus("start");
    for (let e: HTMLElement | null = el; e; e = e.parentElement)
      e.scrollTop = 0;
  });
}

/** Sağ paneldeki açılır bölümün başlık düğmesi. */
function bolum(uyg: Uygulama, sekme: string, ad: string) {
  return uyg.sayfa
    .getByRole("tabpanel", { name: sekme })
    .getByRole("button", { name: new RegExp(`^${ad}`) })
    .first();
}

/** Bölümü açar ya da kapatır. */
async function bolumAc(
  uyg: Uygulama,
  sekme: string,
  ad: string,
  acik: boolean,
): Promise<void> {
  const b = bolum(uyg, sekme, ad);
  if (((await b.getAttribute("aria-expanded")) === "true") !== acik)
    await b.click();
}

/**
 * Bölümü, içinde bulunduğu kaydırılabilir alanın üstünden `bosluk` piksel aşağıya getirir.
 * Yalnızca o alan kayar; sekme şeridi yerinde kalır.
 */
async function bolumeKaydir(
  uyg: Uygulama,
  sekme: string,
  ad: string,
  bosluk = 0,
): Promise<void> {
  await bolum(uyg, sekme, ad).evaluate((el, b) => {
    let alan = el.parentElement;
    while (alan) {
      const tasma = getComputedStyle(alan).overflowY;
      if (
        (tasma === "auto" || tasma === "scroll") &&
        alan.scrollHeight > alan.clientHeight
      )
        break;
      alan = alan.parentElement;
    }
    if (!alan) return;
    const fark =
      el.getBoundingClientRect().top - alan.getBoundingClientRect().top;
    alan.scrollTop += fark - b;
  }, bosluk);
  await uyg.sayfa.waitForTimeout(300);
}

/** Metindeki kelimeyi seçip Dil panelinin Kelime sekmesinde açar (F7). */
async function kelimeyeBak(
  uyg: Uygulama,
  kelime: string,
  baslik: string,
): Promise<void> {
  await uyg.sekme("Dil", "Kelime");
  await uyg.sec(kelime);
  await uyg.sayfa.keyboard.press("F7");
  const panel = uyg.sayfa.getByRole("tabpanel", { name: "Kelime" });
  await expect(
    panel.getByRole("heading", { name: baslik, exact: true }),
  ).toBeVisible({
    timeout: 30_000,
  });
  await expect(
    panel.getByRole("button", { name: /^Kök ve ekler/ }),
  ).toBeVisible({
    timeout: 30_000,
  });
  await uyg.sayfa.waitForTimeout(1500);
}

/** Eşit sayıda kelimeden oluşan iki metnin kelime bazlı farkı (arka ucun biçiminde). */
function kelimeFarki(asil: string, yeni: string) {
  const a = asil.split(" ");
  const y = yeni.split(" ");
  const parcalar: { type: "equal" | "delete" | "insert"; text: string }[] = [];
  const ekle = (type: "equal" | "delete" | "insert", text: string) => {
    const son = parcalar[parcalar.length - 1];
    if (son?.type === type) son.text += text;
    else parcalar.push({ type, text });
  };
  a.forEach((k, i) => {
    const bosluk = i < a.length - 1 ? " " : "";
    if (k === y[i]) ekle("equal", k + bosluk);
    else {
      ekle("delete", k);
      ekle("insert", y[i]);
      if (bosluk) ekle("equal", bosluk);
    }
  });
  return parcalar;
}

// --- Görüntüler ---------------------------------------------------------------------------

test.describe("İlk açılış (boş veri dizini)", () => {
  test.skip(
    MODELLI,
    "İlk açılış penceresi yalnızca boş veri diziniyle açılır.",
  );

  test("09-ilk-acilis", async ({ uyg }) => {
    const soru = uyg.sayfa.getByRole("dialog", {
      name: "Akıllı özellikleri indir",
    });
    await expect(soru).toBeVisible();
    await cek(uyg, "09-ilk-acilis.png");
    // Hiçbir şey indirilmez.
    await soru.getByRole("button", { name: "Şimdi değil" }).click();
  });
});

test.describe("Ekran görüntüleri (küçük modeller kurulu)", () => {
  test.skip(
    !MODELLI,
    "KATIP_E2E_VERI verilmedi; modele bağlı görüntüler alınamaz.",
  );

  test("02-dil-kelime", async ({ uyg }) => {
    await belge(uyg, "Kıyıdaki Ev", KIYI);
    await kelimeyeBak(uyg, "emek", "emek");
    await cek(uyg, "02-dil-kelime.png");
  });

  test("03-dil-kok-ekler", async ({ uyg }) => {
    await belge(uyg, "Kıyıdaki Ev", KIYI);
    await kelimeyeBak(uyg, "gözlerimizden", "göz");
    await bolumeKaydir(uyg, "Kelime", "Kök ve ekler");
    await cek(uyg, "03-dil-kok-ekler.png");
  });

  test("04-dil-cekim", async ({ uyg }) => {
    await belge(uyg, "Kıyıdaki Ev", KIYI);
    await kelimeyeBak(uyg, "gitmek", "gitmek");
    await bolumAc(uyg, "Kelime", "Çekim", true);
    await bolumeKaydir(uyg, "Kelime", "Çekim");
    await cek(uyg, "04-dil-cekim.png");
  });

  test("05-deyimler", async ({ uyg }) => {
    await belge(uyg, "Kıyıdaki Ev", KIYI);
    await uyg.sekme("Dil", "Deyimler");
    const panel = uyg.sayfa.getByRole("tabpanel", { name: "Deyimler" });
    // Türkçe karakter yazmadan arama.
    await panel
      .getByPlaceholder("Deyim ya da atasözü ara…")
      .fill("gozden dusmek");
    await expect(panel).toContainText("gözden düşmek", { timeout: 30_000 });
    await cek(uyg, "05-deyimler.png");
  });

  test("06-metin", async ({ uyg }) => {
    await belge(uyg, "Kıyıdaki Ev", KIYI);
    await uyg.sekme("Dil", "Metin");
    await expect(bolum(uyg, "Metin", "Tekrarlanan kökler")).toBeVisible({
      timeout: 30_000,
    });
    await bolumAc(uyg, "Metin", "Tekrarlanan kökler", true);
    await expect(
      uyg.sayfa
        .getByRole("list", { name: "Tekrarlanan kökler" })
        .getByRole("listitem")
        .first(),
    ).toBeVisible({ timeout: 30_000 });
    await bolumeKaydir(uyg, "Metin", "Tekrarlanan kökler");
    await cek(uyg, "06-metin.png");
  });

  test("07-kaynaklar", async ({ uyg }) => {
    await belge(uyg, "Kıyıdaki Ev", KIYI);
    await uyg.sekme("Dil", "Kaynaklar");
    await uyg.sayfa.waitForTimeout(1500);
    await cek(uyg, "07-kaynaklar.png");
  });

  test("08-yazim", async ({ uyg }) => {
    await belge(uyg, "Kıyıdaki Ev", YAZIM);
    await uyg.sekme("Dil", "Metin");
    const hata = uyg.sayfa.locator(".ProseMirror .spell-error", {
      hasText: "Herkez",
    });
    await expect(hata).toBeVisible({ timeout: 30_000 });
    await hata.click({ button: "right" });
    await expect(
      uyg.sayfa.getByRole("menu", { name: /Yazım önerileri: Herkez/ }),
    ).toBeVisible();
    await cek(uyg, "08-yazim.png", false);
  });

  test("12-dilbilgisi", async ({ uyg }) => {
    await belge(uyg, "Kıyıdaki Ev", DILBILGISI);
    await uyg.sekme("Düzeltmeler");
    const panel = uyg.sayfa.getByRole("tabpanel", { name: /Düzeltmeler/ });
    await panel.getByRole("button", { name: "Dil bilgisini denetle" }).click();
    await expect(
      panel.getByRole("button", { name: "Öneriyi onayla" }).first(),
    ).toBeVisible({
      timeout: 120_000,
    });
    // Denetim bitince ilerleme çubuğunun yerine düğme geri gelir.
    await expect(
      panel.getByRole("button", { name: "Dil bilgisini denetle" }),
    ).toBeVisible({
      timeout: 120_000,
    });
    await basaDon(uyg);
    await cek(uyg, "12-dilbilgisi.png");
  });

  test("18-noktalama", async ({ uyg }) => {
    await belge(uyg, "Kıyıdaki Ev", NOKTALAMA);
    await uyg.sekme("Düzeltmeler");
    const panel = uyg.sayfa.getByRole("tabpanel", { name: /Düzeltmeler/ });
    await panel.getByRole("button", { name: "Noktalamayı denetle" }).click();
    await expect(
      panel.getByRole("button", { name: "Öneriyi onayla" }).first(),
    ).toBeVisible({
      timeout: 120_000,
    });
    await expect(
      panel.getByRole("button", { name: "Noktalamayı denetle" }),
    ).toBeVisible({
      timeout: 120_000,
    });
    await basaDon(uyg);
    await cek(uyg, "18-noktalama.png");
  });

  test("15-editor-okumasi", async ({ uyg }) => {
    await belge(uyg, "Dönüş", mdHtml(EDITOR));
    await uyg.sekme("Dil", "Editör");
    const panel = uyg.sayfa.getByRole("tabpanel", { name: "Editör" });
    await expect(panel).toContainText("çelişiyor", { timeout: 120_000 });
    await bolumAc(uyg, "Editör", "1 · Noktalama ve dil bilgisi", false);
    await cek(uyg, "15-editor-okumasi.png");
  });

  test("17-dipnot", async ({ uyg }) => {
    await belge(uyg, "Kıyıdaki Ev", DIPNOT);
    await uyg.sekme("Düzeltmeler");
    await expect(uyg.sayfa.getByLabel("2. dipnotun metni")).toBeVisible();
    await cek(uyg, "17-dipnot.png");
  });

  test("13-istatistik", async ({ uyg }) => {
    await ornek(uyg);
    await uyg.sekme("Dil", "Metin");
    await expect(bolum(uyg, "Metin", "Deyim ve atasözleri")).toBeVisible({
      timeout: 60_000,
    });
    await bolumeKaydir(uyg, "Metin", "İstatistikler");
    await cek(uyg, "13-istatistik.png");
  });

  test("14-uslup", async ({ uyg }) => {
    await belge(uyg, "Kıyıdaki Ev", USLUP);
    await uyg.sekme("Dil", "Metin");
    await expect(bolum(uyg, "Metin", "Deyim ve atasözleri")).toBeVisible({
      timeout: 60_000,
    });
    await expect(bolum(uyg, "Metin", "Üslup")).toBeVisible({ timeout: 60_000 });
    await bolumeKaydir(uyg, "Metin", "Deyim ve atasözleri");
    await cek(uyg, "14-uslup.png");
  });

  test("20-kisiler-duygu", async ({ uyg }) => {
    // Model isteyen çözümlemeler: kişi/yer dizini ve duygu akışı.
    await belge(uyg, "Kıyıdaki Ev", mdHtml(OYKU));
    await uyg.sekme("Dil", "Metin");
    await expect(bolum(uyg, "Metin", "Kişiler ve yerler")).toBeVisible({
      timeout: 60_000,
    });
    await bolumAc(uyg, "Metin", "Anlamsal arama", false);
    await bolumAc(uyg, "Metin", "Anlam benzerliği", false);
    await bolumAc(uyg, "Metin", "Kişiler ve yerler", true);
    await bolumAc(uyg, "Metin", "Duygu akışı", true);
    const panel = uyg.sayfa.getByRole("tabpanel", { name: "Metin" });
    await panel.getByRole("button", { name: "Adları çıkar" }).click();
    await expect(
      panel.getByRole("button", { name: "Yenile" }).first(),
    ).toBeVisible({
      timeout: 200_000,
    });
    await panel.getByRole("button", { name: "Duygu akışını çıkar" }).click();
    await expect(
      panel.getByRole("button", { name: "Duygu akışını çıkar" }),
    ).toHaveCount(0);
    await expect(panel.getByRole("button", { name: "Durdur" })).toHaveCount(0, {
      timeout: 200_000,
    });
    await bolumeKaydir(uyg, "Metin", "Kişiler ve yerler");
    await basaDon(uyg);
    await cek(uyg, "20-kisiler-duygu.png");
  });

  test("16-bul-degistir", async ({ uyg }) => {
    await ornek(uyg);
    await uyg.sekme("Düzeltmeler");
    await uyg.editor.focus();
    await uyg.sayfa.keyboard.press("Control+h");
    const cubuk = uyg.sayfa.getByRole("search", { name: "Bul ve değiştir" });
    await cubuk.getByLabel("Arama türü").selectOption("kok");
    await cubuk.getByLabel("Aranacak metin").fill("elçi");
    await cubuk.getByLabel("Yerine konacak metin").fill("sefir");
    await expect(cubuk.getByRole("status")).toHaveText(/^1 \/ \d+$/, {
      timeout: 30_000,
    });
    await expect(
      cubuk.getByRole("button", { name: "Tümünü", exact: true }),
    ).toBeEnabled();
    await cek(uyg, "16-bul-degistir.png");
    await uyg.kapat();
  });

  test("19-dosya-menusu", async ({ uyg }) => {
    await ornek(uyg);
    await uyg.sekme("Düzeltmeler");
    await uyg.sayfa.getByRole("button", { name: "Dosya", exact: true }).click();
    await expect(
      uyg.sayfa.getByRole("menuitem", { name: /Dışa aktar/ }),
    ).toBeVisible();
    await cek(uyg, "19-dosya-menusu.png", false);
    await uyg.kapat();
  });

  test("10-ayarlar", async ({ uyg }) => {
    await ornek(uyg);
    await uyg.sayfa
      .getByRole("button", { name: "Ayarlar", exact: true })
      .click();
    const pencere = uyg.sayfa.getByRole("dialog", { name: "Ayarlar" });
    await expect(pencere.getByText("Trendyol-LLM-8B-T1")).toBeVisible({
      timeout: 30_000,
    });
    // Küçük modellerin sonu ve iki modellik katalog aynı karede görünsün.
    await pencere
      .getByRole("heading", { name: "GGUF Model Kataloğu" })
      .evaluate((el) => el.scrollIntoView({ block: "center" }));
    await cek(uyg, "10-ayarlar.png");
    await uyg.kapat();
  });

  test("11-koyu-tema", async ({ uyg }) => {
    await ornek(uyg);
    await kelimeyeBak(uyg, "halının", "halı");
    await uyg.sayfa.getByRole("button", { name: "Gece modu" }).click();
    await expect(
      uyg.sayfa.getByRole("button", { name: "Gündüz modu" }),
    ).toBeVisible();
    await cek(uyg, "11-koyu-tema.png");
    await uyg.sayfa.getByRole("button", { name: "Gündüz modu" }).click();
  });

  test("01-duzeltme", async ({ uyg }) => {
    const s = uyg.sayfa;
    await belge(uyg, "Kıyıdaki Ev", AI_METIN);
    await uyg.sekme("Düzeltmeler");
    // Sohbet modeli kurulu değil: arayüzün arka uca gönderdiği iki çağrı (sunucu durumu ve
    // paragraf düzeltme) burada yanıtlanır. Uygulamanın geri kalanı gerçek çalışır.
    const yanitla = (govde: unknown) => ({
      status: 200,
      headers: {
        "Content-Type": "application/json",
        "Tauri-Response": "ok",
        "Access-Control-Allow-Origin": "*",
        "Access-Control-Expose-Headers": "Tauri-Response",
      },
      body: JSON.stringify(govde),
    });
    await s.route("http://ipc.localhost/**", async (yol) => {
      const istek = yol.request();
      const komut = new URL(istek.url()).pathname.slice(1);
      if (istek.method() === "POST" && komut === "get_llm_status") {
        await yol.fulfill(
          yanitla({
            running: true,
            healthy: true,
            endpoint: "http://127.0.0.1:8080",
            modelPath: "",
            lastError: "",
          }),
        );
      } else if (istek.method() === "POST" && komut === "improve_paragraph") {
        const { paragraphId } = istek.postDataJSON() as { paragraphId: string };
        await yol.fulfill(
          yanitla({
            paragraphId,
            summary: "3 düzeltme önerildi.",
            original: AI_ASIL,
            improved: AI_DUZELTILMIS,
            diffs: kelimeFarki(AI_ASIL, AI_DUZELTILMIS),
            changeType: "grammar",
            ruleName: "",
          }),
        );
      } else {
        await yol.continue();
      }
    });
    try {
      await expect(s.getByRole("button", { name: "AI Hazır" })).toBeVisible({
        timeout: 20_000,
      });
      await uyg.sec("Annem");
      await s.keyboard.press("ArrowLeft");
      await s.getByRole("button").filter({ hasText: "AI İyileştir" }).click();
      const panel = s.getByRole("tabpanel", { name: /Düzeltmeler/ });
      await expect(panel.getByText("AI önerisi")).toBeVisible({
        timeout: 30_000,
      });
      await cek(uyg, "01-duzeltme.png");
    } finally {
      await s.unroute("http://ipc.localhost/**");
    }
    await expect(s.getByRole("button", { name: "AI Kapalı" })).toBeVisible({
      timeout: 20_000,
    });
  });
});
