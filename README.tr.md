# MemoryWatch Lite v0.11.0

Windows için hafif bir performans yardımcısı. Uygulamalar arasındaki geçişlerinizi öğrenir, bellek baskısını izler ve seçtiğiniz boşta kalan uygulamanın bellek önceliğini kısa süreliğine düşürebilir. Amaç, etkin işlerinize kaynak bırakmaktır.

[Windows x64 indir](https://github.com/EzerchE/MemoryWatch-Lite/releases/latest) · [Geliştirmeyi destekle](https://buymeacoffee.com/ezerche) · [English](https://github.com/EzerchE/MemoryWatch-Lite)

## Başlarken

Önce eski sürümden tepsi menüsüyle çıkın. ZIP dosyasının SHA-256 özetini doğrulayın, arşivi çıkarın ve **MemoryWatchLite.exe** dosyasını yönetici yetkisi vermeden çalıştırın. Windows 11 22H2 veya üzeri, x64 ve x64 Visual C++ çalışma zamanı gerekir. EXE imzasızdır.

- **Taşınabilir kullanım** — Çalıştırmanız yeterli. Kurulum ve başlangıç kaydı yapılmaz. Durum ve ayarlar için tepsi simgesine tıklayın.
- **Install for this user** — EXE'yi %LOCALAPPDATA%\MemoryWatchLite klasörüne kopyalar ve klasörü açar. Otomatik başlatma ayrı bir seçimdir. Açık taşınabilir kopya siz çıkana kadar çalışır. Sonraki açılışta kurulu kopyayı kullanın.
- **Start at Windows sign-in** — Kurulu kopyanın menüsünden Windows oturum açılışında çalışmayı açıp kapatın. Eski başlangıç kısayollarını ayrıca kontrol edin.
- **Kaldırma veya güncelleme** — Kaldırmadan önce kurulu kopyada otomatik başlatmayı kapatın. Menüden çıkıp yalnızca kurulu EXE'yi silin. Güncellemek için çıktıktan sonra EXE'yi yeni dosyayla değiştirin. Kurulum mevcut dosyaların üzerine yazmaz.

## İsteğe bağlı arka plan desteği

Başlangıçta kapalıdır. **Choose a background app** seçeneğine tıklayın ve 30 saniye içinde desteklenen uygulamaya geçin. İşlem adını ve kimliğini doğrulayın. Devam eden işi olmayan tek bir uygulamayı seçin ve pencerelerini simge durumuna küçültün. Not Defteri, Paint, Hesap Makinesi, Fotoğraflar, Karakter Eşlem, SumatraPDF ve IrfanView standart işlem adlarıyla desteklenir. Windows izinleri gereklidir.

Kullanılabilir bellek fiziksel kapasitenin %5'ine indiğinde (eşik 128–1024 MiB aralığında tutulur) seçilen işlem kontrol edilir. Etkin veya sırada olduğu tahmin edilen uygulama korunur. CPU ve G/Ç sayaçları 15 saniye değişmezse bellek önceliği 10 saniyeliğine düşürülebilir. Etkinlik, uygulamaya dönüş veya menüyü açma erken geri yüklemeyi tetikler. İki dakika boyunca tekrar uygulanmaz. **Remove** ile seçimi kaldırabilirsiniz. Seçim oturum sonunda silinir.

Windows hangi sayfaların RAM'den çıkarılacağına karar verir. Yeniden okuma gecikmeye yol açabilir. Zorla kapatma veya geri yükleme hatasında düşük öncelik hedef uygulama kapanana kadar kalabilir. Normal çıkış için **Exit** kullanın. Program uygulamaları dondurmaz, çalışma kümelerini boşaltmaz ve güç planını değiştirmez.

## Öğrenme ve gizlilik

En fazla 24 uygulama adı ve geçiş alışkanlıkları yalnızca RAM'de tutulur. Pencere başlıkları, tuşlar ve adresler okunmaz. Telemetri ve etkinlik günlüğü yoktur. **Disable automatic memory hints** izleyicinin kendi öncelik değişikliklerini kapatır. **Pause learning and clear history** öğrenmeyi durdurur, uygulama seçimini kaldırır ve geçmişi siler. Yeniden başlatıldığında öğrenme sıfırdan başlar.

[Ölçümler](https://github.com/EzerchE/MemoryWatch-Lite/blob/v0.11.0/BENCHMARK.md) · [Geliştirici araçları](https://github.com/EzerchE/MemoryWatch-Lite/blob/v0.11.0/DIAGNOSTICS.tr.md) · [Ticari olmayan kullanım lisansı](https://github.com/EzerchE/MemoryWatch-Lite/blob/v0.11.0/LICENSE) · [Kahve ısmarla](https://buymeacoffee.com/ezerche)
