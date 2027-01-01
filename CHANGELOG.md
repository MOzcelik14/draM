# Değişiklik Günlüğü (Changelog)

Bu proje [Semantic Versioning](https://semver.org/) kurallarını takip eder.

## [2027.1.3] - 2027-01-01

### İyileştirmeler
- **Yeni `M` Kalem Logosu:** [`assets/logo-mark.svg`](assets/logo-mark.svg), uygulama içi `draw_logo_mark` ve pencere/görev çubuğu `app_icon()` ([`theme.rs`](crates/dram-app/src/theme.rs)) simetrik, sol ayağında bordo silgi + gümüş yüksük ve sağ ayağında açılmış ahşap/grafit uç bulunan **`M`** şeklinde kalem logosuyla yenilendi.
- **Karşılama Ekranı Sadeleştirme:** Üst çubuktaki bağlamsız *Senaryo Dili (`İÇ./DIŞ.` / `INT./EXT.`)* butonu kaldırıldı ([`welcome.rs`](crates/dram-app/src/welcome.rs)); üst çubukta yalnızca tema ve arayüz dili kontrolleri bırakıldı.

---

## [2027.1.2] - 2027-01-01

### Düzeltilenler
- **Arayüz Tofu Karakterleri (`□`):** Varsayılan `egui` arayüz fontunda bulunmayan `U+25BE` (`▾`) ve `U+25A0` (`■`) karakterleri vektör çizimli chevron ([`welcome.rs`](crates/dram-app/src/welcome.rs)) ve kare işaretçi ([`dialogs.rs`](crates/dram-app/src/dialogs.rs)) ile değiştirildi.

---

## [2027.1.1] - 2027-01-01

### Düzeltilenler
- **Linux Dosya Diyaloğu Çökmesi (`rfd`):** `rfd` bağımlılığındaki `tokio` feature'ı aktif Tokio runtime bulunmayan `dram-app` içinde *Dosya Aç / Kaydet / İçe-Dışa Aktar / PDF / Sides* pencerelerinde panic oluşturuyordu; `async-std` (`zbus/async-io`) feature'ına geçilerek düzeltildi (`async-std` crate'i eklenmeden).

### İyileştirmeler
- **Karşılama Ekranı Düzeni (`welcome.rs`):** İçerik dikeyde dengeli ortalandı, başlık/altbilgi ince ayırıcılar ve uyumlu hap butonlarla hizalandı, ana eylem butonları (*Yeni Proje*, *Mevcut Projeyi Aç*, *Senaryo İçe Aktar*) eşit yükseklik (`38px`) ve çerçeveye getirildi, *Şablonlar* ve *Son Projeler* sütun başlıkları ile boş durum kartı piksel hizasına (`250px`) oturtuldu, uzun dosya yollarına kırpma (`truncate`) eklendi.

---

## [2027.1.0] - 2027-01-01

### Bakım ve Güncellemeler
- **2027 İlk Bakım ve Bağımlılık Güncellemesi:** `flate2` (`1.2.0`), `thiserror` (`2.0.30`), `uuid` (`1.30.1`), `tokio` (`1.55.1`), `serde_json` (`1.0.158`), `syn` (`3.0.15`), `proc-macro2` (`1.0.113`), `zbus` (`5.19.3`), `zvariant` (`5.15.3`), `bitflags` (`2.13.4`), `anyhow` (`1.0.106`) ve `cc` (`1.16.0`) dahil 32 uyumlu bağımlılık güncellendi (`zbus` ve `zvariant` 5.x güvenlik yamaları dahil).
- **CI/CD:** `release.yml` yalnızca `v*` etiketlerinde tetiklenecek şekilde düzenlenmiş olup ilk etiketli 2027 sürümü (`v2027.1.0`) yayınlandı.

---

## [2026.12.3] - 2026-12-29

### Eklenenler
- **Sahne Kilitleme, A/B Numaralandırma ve `OMITTED` / `ÇIKARILDI`:** `SceneNumber` yapısına geriye uyumlu (`#[serde(default)]`) `omitted` alanı eklendi. Kilitli sahneler arasına yeni sahne eklendiğinde çakışma önleyici `1`, `1A`, `1B`, `2` (ilk kilitli sahneden önce `A1`) numaralandırması, Sahne Gezgini sağ tık menüsü (`Kilitle/Aç`, `Çıkarıldı İşaretle/Geri Yükle`), Biçim sekmesi sahne numarası düzenleyicisi ve *Belge* menüsünde toplu kilitleme/açma eklendi. Çıkarılan sahneler sayfalama ve PDF çıktısında `ÇIKARILDI` / `OMITTED` olarak gösterilir ve gövde satırları gizlenir.
- **Script Sides PDF Dışa Aktarma:** Karaktere göre filtreleme, çoklu sahne seçimi, isteğe bağlı başlık sayfası ve orijinal kilitli sahne numaralarını koruma desteğiyle ayrı PDF çıktı penceresi eklendi (`extract_script_sides`).
- **Belge İçi Snapshot & Diff:** `.dram` arşivi içinde zaman damgalı taslak kayıtları (`DocumentSnapshot`) tutma, geri yükleme/silme ve sınırlı bellekli LCS tabanlı (`diff_elements`) renkli satır farkı karşılaştırma penceresi eklendi.
- **Komut Paleti (`Ctrl+K`) ve Karakter–Sahne Görünme Matrisi:** Uygulama komutları ve sahne atlamaları için Türkçe duyarlı `Ctrl+K` / `Cmd+K` Komut Paleti ile Raporlar penceresinde tıklanabilir *Görünme Matrisi* sekmesi eklendi.
- **Okuma Modu (`Table Read`):** Salt okunur, ortalanmış kağıt görünümünde karakter repliklerini vurgulama ve `0.9x–1.6x` yazı boyutu ayarı sunan Okuma Modu (`ViewMode::TableRead`) eklendi.

### Düzeltilenler
- `locales/tr/main.ftl` içinde `welcome-menu-hub` satırındaki yazım hatası (`Proje Merkezi...i`) düzeltildi.

---

## [2026.12.2] - 2026-12-25

### Bakım ve Güncellemeler
- **Bağımlılık Güncellemeleri:** `zip` (`9.10.1`), `uuid` (`1.30.0`), `thiserror` (`2.0.24`), `tokio` (`1.55.0`), `libc` (`0.2.192`), `rustix` (`1.1.7`), `zune-jpeg` (`0.5.19`) ve `async-io` (`2.7.0`) dahil 26 uyumlu bağımlılık en güncel sürümlerine güncellendi.

---

## [2026.12.1] - 2026-12-16

### Eklenenler
- **Karşılama Ekranı / Proje Merkezi (`Welcome Screen`):** Uygulama açılışında logo, sürüm, tema/dil/senaryo dili kontrolleri, ana eylemler (*Yeni Proje*, *Mevcut Projeyi Aç*, *Senaryo İçe Aktar*), şablon kartları (*Uzun Metraj*, *Kısa Film*, *Dizi Bölümü*), son projeler listesi (değiştirilme tarihi, klasör yolu, eksik dosya uyarısı, listeyi temizleme), kurtarma bildirimi ve klavye kısayolları erişimi eklendi ([`welcome.rs`](crates/dram-app/src/welcome.rs)).

---

## [2026.12.0] - 2026-12-16

Aralık bakım ve güvenlik sürümü.

### Güvenlik ve Kararlılık
- **Parser Sertleştirmeleri:** `fdx.rs` ve `fadein.rs` XML ayrıştırıcılarına derinlik (`MAX_XML_DEPTH = 256`), boyut (`32 MiB`), eleman sayısı (`200_000`) ve `Event::Eof` kapanmamış etiket kontrolleri eklendi; `fountain.rs` ve `dram_archive.rs` içinde kontrol karakteri temizliği ve `MAX_ELEMENTS` sınırı uygulandı.
- **Atomik Yazım ve PDF Güvenliği:** `write_atomic_with` ve `try_write_recovery` geçici dosyaları `O_EXCL` (`create_new(true)`) ile oluşturacak şekilde güncellendi; `dram-pdf` çıktısında C0 kontrol karakterleri temizlendi (`sanitize_pdf_text`).
- **Bağımlılık Güncellemeleri:** `serde_json` (`1.0.157`), `url` (`2.5.9`), `serde` (`1.0.230`), `owned_ttf_parser` (`0.25.3`), `ab_glyph` (`0.2.33`) ve `pin-project-lite` (`0.2.19`) sürümlerine yükseltilerek bilinen RustSec zafiyetleri ve yanked uyarıları giderildi.

### Test ve Bakım
- **Fuzz ve Edge-Case Testleri:** `fuzz/` paketi (`fuzz_fountain`, `fuzz_fdx`, `fuzz_fadein`, `fuzz_dram_archive`) ile derin XML, symlink atomik yazım, kontrol karakteri ve egzotik Unicode PDF testleri eklendi.
- **Manifest Hijyeni:** Tüm workspace crate `Cargo.toml` dosyalarına `authors.workspace = true` ve `repository.workspace = true` eklendi.

---

## [1.0.2] - 2026-11-25

Veri bütünlüğü, test kapsamı, mimari düzenleme, performans doğrulaması ve platform olgunluğu sürümü.

### Veri Güvenliği ve Dayanıklılık
- **Autosave / Kayıt Senkronizasyonu:** `RecoveryCoordinator` ve `DramManifest.generation` sayacı ile arka plan otomatik kayıtları ile normal kaydetme/kapanış arasındaki yarış durumu giderildi; kapanışta devam eden autosave beklenip doğrulama yapılıyor.
- **Atomik `Batch` Undo/Redo ve Sınırlar:** `EditCommand::Batch` kısmi hata durumunda ters sıra rollback uygular hale getirildi; UUID tabanlı komut varyantları, `UndoLimits` bellek/adet sınırı ve `mark_checkpoint` eklendi.
- **`.dram` Arşiv Güvenliği:** Tekil JSON (`32 MiB`) ve asset (`10 MiB`) sınırlarına ek olarak toplam açılmış arşiv boyutu (`256 MiB`) ve maksimum asset sayısı (`256`) sınırları eklendi.

### Test Altyapısı, Performans ve Mimari
- **Kapsamlı Test Paketleri:** Pagination edge-case testleri, undo/redo derin zincir ve hata rollback testleri, Fountain 1.1 / FDX uyumluluk testleri, PDF yapısal golden reference testleri, Courier Prime font metric doğrulaması (`verify_font_metrics`) ve Linux Türkçe IME regresyon testleri eklendi.
- **Modüler `dram-app` Yapısı:** `main.rs` sorumluluklarına göre `app`, `commands`, `dialogs`, `document`, `panels`, `recovery`, `settings` ve `workspace` modüllerine ayrıldı.
- **Virtualization ve Benchmark:** `editor.rs` içinde sarılan satır sayısına göre off-screen yükseklik tahmini (`estimate_element_height`) iyileştirildi ve 5–500 sayfa sentetik `perf_bench` paketi eklendi.

### Platform ve Erişilebilirlik
- **Linux & macOS Paketleme:** AppStream metadata (`io.github.mozcelik14.dram.metainfo.xml`) ve MIME XML (`dram-mime.xml`) Linux paketlerine eklendi; `release.yml` içine secret tabanlı macOS `codesign` ve notarization adımları eklendi.
- **Erişilebilirlik:** Editör metin alanlarına `WidgetInfo::text_edit` ile yerelleştirilmiş eleman türü etiketleri bağlandı.

---

## [1.0.1] - 2026-11-22

Güvenlik, veri bütünlüğü, yazdırma dayanıklılığı ve arayüz performansına odaklanan bakım sürümü.

### Güvenlik ve Dayanıklılık
- **Bağımlılık Güncellemeleri:** `zip` (`>=9.0.5`, kilitli `9.8.1`) ve `quick-xml` (`>=0.41.0`) sürümlerine yükseltilerek bilinen RustSec zafiyetleri giderildi.
- **Sınırlandırılmış Okuma (ZIP Bomb / DoS Koruması):** `.dram` JSON girdileri, `.fadein` (`document.xml`), `.fdx` ve `.fountain`/`.txt` dosya okumalarına `32 MiB` boyut sınırı (`read_bounded`) eklendi.
- **Yazdırma Güvenliği ve Geçici Dosya Hijyeni:** `dram-print` içinde yazıcı adı ve sayfa aralığı doğrulaması, Unix'te `0600` izinli geçici PDF oluşturma, Windows PowerShell çağrısında çevre değişkeni kullanımı ve yazdırma penceresi/uygulama kapanışında geçici PDF temizliği sağlandı.
- **Atomik Dışa Aktarım ve Şema Göçü:** `.fdx`, `.fadein`, `.fountain`, `.pdf` ve yapılandırma dosyaları geçici dosya + `sync_all` + `rename` ile atomik yazıma geçirildi; `.dram` için `v0 -> v1` yük normalizasyonu eklendi.

### Performans ve CI
- **PDF Font Önbelleği:** `dram-pdf` font yükleme ve Türkçe glif doğrulaması `OnceLock` ile önbelleğe alındı.
- **Arayüz Akıcılığı:** Otomatik kurtarma kaydı arka plan iş parçacığına taşındı, tema uygulaması yalnızca değişimde çalıştırıldı ve yazım denetimi bağlam menüsü açılışıyla sınırlandırıldı.
- **CI:** GitHub Actions iş akışına `macos-ci` derleme ve test işi eklendi.

---

## [1.0.0] - 2026-11-21

İlk kararlı sürüm. `draM.`, Türkçe ve İngilizce senaryo yazımı için saf Rust (`#![forbid(unsafe_code)]`) ile geliştirilmiş tam donanımlı masaüstü senaryo editörü olarak yayınlandı.

### Eklenenler
- **İkili Diyalog (`Dual Dialogue`) Yan Yana Sayfalama ve PDF Çıktısı:** `dram-core` sayfalama motorunda aynı gruptaki sol/sağ karakter ve diyalog blokları yan yana iki sütun olarak yerleştirilir ve `dram-pdf` tarafından hizalı şekilde dışa aktarılır.
- **Editörde Zengin Metin (`LayoutJob`) ve Seçili Metne Stil:** Gömülü Courier Prime Regular, Bold, Italic ve BoldItalic yazı tipleriyle kalın, italik ve altı çizili stiller doğrudan editör kağıdı üzerinde görsel olarak işlenir; `Ctrl+B` / `Ctrl+I` / `Ctrl+U` kısayolları seçili kelime aralığına veya tüm elemana uygulanır.
- **Sayfa Sonu Görsel Ayracı ve Hassas Sahne Atlama:** Önbellekteki sayfalama verisiyle editör kağıdı üzerinde kesikli sayfa geçiş ayraçları ve sayfa numaraları gösterilir; sağ panelden uzak sahnelere tıklandığında editör doğrudan hedef satıra hizalanır.
- **İndeks Kartları (Beat Board) Görünümü:** Sahneleri çok sütunlu kartlar halinde listeleyen, doğrudan kart üzerinden `Synopsis` düzenleme, sahne sırası değiştirme ve editörde açma imkanı sunan alternatif görünüm eklendi.
- **Revizyon Modu ve PDF Kenar Yıldızı (`*`):** Revizyon Modu açıkken düzenlenen ve yeni eklenen satırlar seçili renkle otomatik işaretlenir; PDF çıktıda revizyonlu satırların sağ kenarına `*` basılır.
- **Senaryo Raporları ve CSV Dışa Aktarım:** Karakter (sahne, replik, kelime) ve mekan (`İÇ.`/`DIŞ.`, `GÜN`/`GECE`) dağılım istatistikleri hesaplanır, uygulama içi tablolarda görüntülenir ve CSV olarak dışa aktarılabilir.
- **Satır İçi Otomatik Tamamlama (Inline Popup):** Karakter, Sahne Başlığı ve Geçiş elemanları için odaklı satırın hemen altında klavye (`Yukarı`/`Aşağı`/`Ctrl+Space`/`Esc`) ve fare ile seçilebilir öneri listesi eklendi.
- **Saf Rust Türkçe ve İngilizce Yazım Denetimi (`Spellcheck`):** Türkçe ek soyucu, belgedeki karakter ve mekan adlarını otomatik tanıma, kalıcı kullanıcı sözlüğü (`user_dict.txt`), kırmızı alt çizgi vurgusu ve sağ tık düzeltme önerileri eklendi.
- **Gömülü Referans Görselleri (`embedded_assets`):** Notlar sekmesine PNG/JPEG referans görseli ekleme, küçük önizleme, tam boy görüntüleme ve görselleri doğrudan `.dram` ZIP arşivine gömme desteği eklendi.
- **Proje Şablonları ve Başlık Sayfası Canlı Önizlemesi:** Türkçe ve İngilizce Uzun Metraj Film, Kısa Film ve Dizi Bölümü şablonları ile Başlık Sayfası düzenleyicisinde anlık kağıt önizleme kartı eklendi.
- **CLI Dosya Açma ve Son Kullanılanlar:** `dram <dosya>` argümanı ile `.dram`, `.fountain`, `.fdx` ve `.fadein` dosyalarını doğrudan açma ve kalıcı *Dosya -> Son Kullanılanlar* menüsü eklendi.

### İyileştirmeler
- Genel arayüz ölçeği (`1.08x`), üst araç çubuğu dikey ortalama, belirgin öneri şeridi, sabit sütunlu biçim listesi ve uçtan uca orantılı sağ panel sekme hizalaması tamamlandı.

---

## [0.1.0] - 2026-11-16

### Eklenenler
- 15 saniyede bir otomatik kayıt ve açılışta çökme kurtarma (*Kurtar / Yoksay*) penceresi.
- Sayfalama önbelleği (`PaginatedDocument` caching) ve 120 elemandan uzun senaryolar için editör sanallaştırması.
- Satır içi stil kısayolları (`Ctrl+B`, `Ctrl+I`, `Ctrl+U`) ve düzenleme sırasında `TextRun` stil koruması.
- `Fountain -> Document -> .dram -> Document -> PDF` uçtan uca entegrasyon testi.
- `LICENSE-MIT`, `LICENSE-APACHE` dosyaları ve genişletilmiş `FORMAT.md` JSON şema örnekleri.

---

## [0.0.1] - 2026-11-16

### Eklenenler
- İlk halka açık önizleme sürümü: `.dram`, Fountain, FDX, Fade In ve saf Rust PDF (`krilla` + gömülü Courier Prime) desteği, Türkçe/İngilizce arayüz ve Linux X11/ibus Türkçe IME desteği.
