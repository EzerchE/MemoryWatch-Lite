# MemoryWatch Lite v0.13.0

Windows için hafif bir performans yardımcısı. Uygulamalar arasındaki geçişlerinizi öğrenir, bellek baskısını izler ve seçtiğiniz boşta kalan uygulamanın bellek önceliğini kısa süreliğine düşürebilir. Amaç, etkin işlerinize kaynak bırakmaktır.

[Windows x64 indir](https://github.com/EzerchE/MemoryWatch-Lite/releases/latest/download/MemoryWatchLite.exe) · [Geliştirmeyi destekle](https://buymeacoffee.com/ezerche) · [English](https://github.com/EzerchE/MemoryWatch-Lite)

## Tek dosya, iki çalışma biçimi

Eski sürüm açıksa menüsünden çıkın. **MemoryWatchLite.exe** dosyasını yazılabilir bir klasöre indirip yönetici izni vermeden açın. Windows 11 22H2 veya üzeri, x64 ve Visual C++ x64 çalışma zamanı gerekir. İlk EXE'nin Authenticode imzası yoktur. SHA-256 değerini sürüm notlarıyla karşılaştırın.

- **Portable** dosyanın bulunduğu klasörde çalışır ve başlangıç kaydı oluşturmaz. İndirilen dosyayı elle açtığınızda tercih yeniden sorulur.
- **Install for this user** dosyayı %LOCALAPPDATA%\MemoryWatchLite Desktop klasörüne kopyalar ve kurulu sürümü çalıştırır. İsterseniz **Start at Windows sign-in** kutusunu işaretleyin. Kurulu kopya doğrudan açılır.
- **Settings** menüsünde başlangıç, öğrenme, CPU uyarıları, bellek önceliği ve arka plan uygulaması ayarları vardır. Taşınabilir kullanımdan otomatik başlangıca geçmek için **Install and start at sign-in** seçeneğini kullanın. Başlangıç tercihi kalıcıdır. Öğrenme ve uyarı ayarları oturum içindir.
- **Status** menüsünde CPU ve bellek durumu, tahminler, sürüm ve lisans bulunur. Menü açıldığında geçici öncelik değişiklikleri geri alınır.
- Kaldırmak için kurulu kopyada otomatik başlatmayı kapatın, **Exit** ile çıkın ve kurulu EXE'yi silin. Kurulum mevcut dosyaların üzerine yazmaz. Tanınan eski başlangıç kaydı yalnızca onayınızla değiştirilir.

## Tek tıkla güncelleme

v0.12 veya daha eski bir sürümden bir kez elle geçin. Bundan sonra **Check and update** seçeneği GitHub'daki sürüm imzasını ve EXE özetini doğrular. Yalnızca MemoryWatch yeniden başlar. Dosya adını değiştirmeyin. Windows PowerShell 5.1 yardımcısı sadece istek üzerine çalışır. Açık anahtar uygulamaya gömülüdür. Güncellemeden önce öncelikler geri yüklenir, yeni oturumda öğrenme sıfırdan başlar.

Doğrulama başarısızsa güncelleme yapılmaz. Yeni sürüm başlatılamazsa veya açılışta kapanırsa yardımcı işlem eski sürüme dönmeyi dener. Açılış doğrulanamazsa yedek EXE'nin yanında kalır. Elle geri yüklemeden önce Live'ı kapatın. Sürekli çalışan güncelleme servisi veya zamanlanmış görev yoktur.

## Öğrenen performans uyarıları

Öğrenme açıkken sekiz geçerli uygulama geçiş aralığıyla sistemin normal CPU yükü öğrenilir. En az 15 saniyeyi kapsayan art arda üç aralıkta yük hem %85'e ulaşır hem de öğrenilen ortalamayı en az 20 yüzde puanı geçerse uyarı verilir. CPU uyarıları arasında en az 30 dakika vardır. Bellek baskısında bellek uyarısı önceliklidir. Windows bildirimleri engelleyebilir.

Menüde ortalamayı ve olağandışı dönem sayısını görebilirsiniz. Uygulama geçişi yoksa yüksek yük fark edilmeyebilir. Uyarı belirli bir uygulamayı suçlamaz ve çalışan işlemleri değiştirmez.

## İsteğe bağlı arka plan desteği

Başlangıçta kapalıdır. **Choose a background app** seçeneğine tıklayın ve 30 saniye içinde desteklenen uygulamaya geçin. İşlem adını ve kimliğini doğrulayın. Devam eden işi olmayan tek bir uygulamayı seçin ve pencerelerini simge durumuna küçültün. Not Defteri, Paint, Hesap Makinesi, Fotoğraflar, Karakter Eşlem, SumatraPDF ve IrfanView standart işlem adlarıyla desteklenir. Windows izinleri gereklidir.

Kullanılabilir bellek fiziksel kapasitenin %5'ine indiğinde (eşik 128–1024 MiB aralığında tutulur) seçilen işlem kontrol edilir. Etkin veya sırada olduğu tahmin edilen uygulama korunur. CPU ve G/Ç sayaçları 15 saniye değişmezse bellek önceliği 10 saniyeliğine düşürülebilir. Etkinlik, uygulamaya dönüş veya menüyü açma erken geri yüklemeyi tetikler. İki dakika boyunca tekrar uygulanmaz. **Remove** ile seçimi kaldırabilirsiniz. Seçim oturum sonunda silinir.

Windows hangi sayfaların RAM'den çıkarılacağına karar verir. Yeniden okuma gecikmeye yol açabilir. Zorla kapatma veya geri yükleme hatasında düşük öncelik hedef uygulama kapanana kadar kalabilir. Normal çıkış için **Exit** kullanın. Program uygulamaları dondurmaz, çalışma kümelerini boşaltmaz ve güç planını değiştirmez.

## Öğrenme ve gizlilik

En fazla 24 uygulama adı ve geçiş alışkanlıkları yalnızca RAM'de tutulur. Pencere başlıkları, tuşlar ve adresler okunmaz. Telemetri ve etkinlik günlüğü yoktur. **Automatic memory hints** seçimini kaldırmak izleyicinin kendi öncelik değişikliklerini kapatır. **Learn app switches** seçimini kaldırmak öğrenmeyi durdurur, uygulama seçimini kaldırır ve geçmişi siler. Yeniden başlatıldığında öğrenme sıfırdan başlar.

[Ölçümler](https://github.com/EzerchE/MemoryWatch-Lite/blob/v0.13.0/BENCHMARK.md) · [Geliştirici araçları](https://github.com/EzerchE/MemoryWatch-Lite/blob/v0.13.0/DIAGNOSTICS.tr.md) · [Ticari olmayan kullanım lisansı](https://github.com/EzerchE/MemoryWatch-Lite/blob/v0.13.0/LICENSE) · [Kahve ısmarla](https://buymeacoffee.com/ezerche)
