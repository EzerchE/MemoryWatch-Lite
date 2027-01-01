# MemoryWatch Lite

Windows x64 için taşınabilir RAM izleyicisi. Live bellek baskısını bildirir. Uygulama bazında RAM ölçümü için ayrı tanılama modları bulunur.

[Son sürümü indir](https://github.com/EzerchE/MemoryWatch-Lite/releases/latest) · [Projeyi destekle](https://buymeacoffee.com/ezerche) · [English](README.md)

## Performans hedefi

Amaç, her cihazda kullanıcının yaptığı işin hızlı ve kesintisiz sürmesidir. Windows kullanılabilir belleği yararlı önbellekler için kullanabilir. 1–2 MiB hedefi yalnızca Live'ın kendi özel fiziksel belleği içindir. Gelecek iyileştirmeleri aynı cihaz ve iş yükünde uygulamaya dönüş süresi, bellek baskısı ve diskten yeniden okuma maliyetiyle değerlendireceğiz. Live v0.10 uyarı zamanlamasını ayarlar ve kendi bellek önceliğini geçici olarak düşürebilir. Diğer uygulamalar ve güç ayarları korunur.

## Otomatik bellek önceliği

Live açıldığında bu özellik etkindir. Bellek alanı daraldığında ve öğrenilen geçişler kullanılabilir RAM'in azalabileceğini gösterdiğinde Live kendi bellek önceliğini düşürebilir. Windows hangi sayfaların RAM'den çıkarılacağına karar verir. Öncelik 30 saniye sonra veya menüyü açtığınızda geri yüklenir. Daha önce çıkarılmış sayfaların yeniden okunması gerekebilir.

Menüde **Applied** uygulama sayısını, **Restored** geri yükleme sayısını gösterir. **Disable automatic memory hints** seçeneği ile öğrenme devam ederken özelliği kapatabilirsiniz. Tercih mevcut oturum için geçerlidir. Öğrenmeyi durdurmak da otomatik müdahaleyi durdurur. Bu özellik yalnızca Tray.exe'yi etkiler. RAM tasarrufu veya hız artışı garanti edilmez.

## Uyarlanabilir performans motoru

Öğrenme açıkken simgeye tıklayın. Menüde güç kaynağı, fiziksel bellek kapasitesi, bellek durumu ve hesaplanan eşik görünür.

- **Learning** aşamasında eşik cihazın kapasitesine dayanır.
- **Session** aşamasında uygulama geçişleri arasındaki kullanılabilir RAM düşüşleri hesaba katılır.
- **Next app** aşamasında tahmin edilen uygulama ön plandayken gözlenen düşüşler kullanılır. Bu ölçümü arka plan işleri de etkileyebilir.

Eşik RAM ayırmaz ve tek başına uyarı oluşturmaz. Windows düşük bellek sinyali verdiğinde kalan bellek kritikse Live üç saniye içinde yeniden kontrol etmeyi hedefler. Bellek payı yeterliyse pilde çalışma veya yakın zamandaki yoğun işlemci yükü kontrolü iki saniye erteleyebilir.

## Live v0.10.0 kullanımı

1. ZIP dosyasının SHA-256 değerini doğrulayın ve hesabınıza ait yeni bir klasöre çıkarın. Windows 11 22H2 veya üzeri ve x64 Visual C++ çalışma zamanı gerekir. Uygulama imzasızdır.
2. Yönetici izni vermeden **Tray.exe** çalıştırın. Simgenin üzerine gelerek kullanılabilir RAM'i okuyun. Menü için simgeye tıklayın. Aynı oturumda yalnızca bir mod çalışır.
3. Mod değiştirmeden veya güncellemeden önce menüden çıkın ya da **StopWatch.exe** çalıştırın. Paket otomatik başlangıç kaydı veya servis oluşturmaz.

Live, Windows'un bellek sinyallerini bekler. Düşük bellek sinyalinde simge kehribar rengine döner. Yeterli bellek sinyalinde tekrar turkuaz olur. Ara bölgede son durum korunur. İşlem taraması ve düzenli CSV kaydı yapılmaz. Tarayıcı kendi bellek ayarlarını kullanır. Eklenti gerekmez.

İlk kontrol için temel süre dokuz saniyedir. Donanım ve iş yükü bu süreyi değiştirir. İki yerel sayaç, kısa ve uzun süren bellek baskısı dönemlerine göre beklemeyi 3–15 saniye arasında ayarlar. Her dönem için en fazla bir uyarı gösterilir ve iki uyarı arasında en az 30 dakika geçer. Sayaçlar oturum sonunda sıfırlanır. Live servisleri dondurmaz, sekmeleri kapatmaz ve başka uygulamaların belleğini boşaltmaz.

## Pasif öğrenme

Live açıldığında öğrenme otomatik başlar. Simgeye tıklayarak bir sonraki uygulama tahminini ve kaç tahminin tuttuğunu görebilirsiniz. Yüzde, geçmiş geçişlerdeki ağırlıklı payı gösterir. **Pause learning and clear history** öğrenmeyi durdurur ve geçmişi siler. **Start app learning** veya yeniden başlatma ile sıfırdan öğrenir. Windows gözleme izin vermese de bellek uyarıları çalışır.

Başlangıçta ve ön plandaki pencere değiştiğinde yalnızca ilgili uygulamanın çalıştırılabilir dosya adı sorgulanır. En fazla 24 ad ve geçiş sayaçları RAM'de tutulur. Aynı dosya adını kullanan uygulamalar birlikte değerlendirilir. Bazı adlar ve hızlı geçişler atlanabilir. Tahmin menüde uygulama adı gösterebilir. Pencere başlıkları, tuşlar ve adresler okunmaz. Geçmiş diske kaydedilmez. Tahminler uygulamaların çalışmasını etkilemez. [Teknik ayrıntılar ve ölçümler](BENCHMARK.md)

## İsteğe bağlı tanılama

**MemoryWatchLite.exe** uygulama bazında ölçüm için kullanılır. İlk ölçümü hemen, diğerlerini 30 saniyede bir **apps-v5.csv** dosyasına yazar. **View.ps1** özeti gösterir. Aşağıdaki uygulama ölçümleri ve günlükler yalnızca örnekleme yapan modlarda geçerlidir.

Chrome, Edge, Firefox ve WebView2 ayrı gruplar halinde izlenir. **extra-apps.example.txt** dosyasını **extra-apps.txt** adıyla kopyalayıp her satıra bir program adını .exe uzantısı olmadan yazın. En fazla 12 ek uygulama izlenebilir.

**WebView2** için [WinForms bileşeni](webview2/README.md) yalnızca bunu kendi koduna ekleyen uygulamalarda çalışır. Uygulama, yeniden oluşturulabilir bir görünümü gizledikten ve güvenli olduğunu doğruladıktan sonra serbest bırakabilir. Başka uygulamaların içeriğine müdahale edilmez.

## Sonuçlar

- **privateWSKiB** bellekteki özel fiziksel sayfaları, **commitKiB** ayrılmış özel belleği gösterir. Bu değerleri toplamayın.
- Kullanılabilir RAM 1024 MiB altına indiğinde baskı başlar, 1536 MiB ve üzerinde sona erer.
- **large_under_pressure** fiziksel RAM'in en az yüzde 10'unu kullanan grubu bellek baskısı sırasında işaretler.
- **growing** yaklaşık beş dakikada 128 MiB veya daha fazla büyümeyi işaretler. Bu tek başına bellek sızıntısı kanıtı değildir.
- **Adaptive.exe** isteğe bağlıdır. Önce varsayılan izleyiciyi kapatın. Bu mod desteklenen tarayıcıların en az 60 saniye boşta kalan çökme raporlama ve depolama yardımcılarının bellek önceliğini baskı sırasında bir kademe düşürebilir. Windows ne kadar bellek boşaltacağına karar verir. Belirli bir tasarruf garanti edilmez.
- İşlem hareketlendiğinde, baskı geçtiğinde veya normal çıkışta öncelik geri yüklenmeye çalışılır. Zorla kapatma durumunda yardımcı işlem kapanana kadar düşük öncelik kalabilir.

## v0.5.0 ile kalıcı geçmiş ve bellek yönetimi

**Reclaim.exe**, tamamlanan beş dakikalık ölçümlerin özetini aynı klasördeki **history-v1.mwl** dosyasına kaydeder. Yeniden başlatma sonrasında aynı klasörden çalıştırın. Uyumlu yeni sürüme geçerken izleyiciyi durdurup bu dosyayı yeni özel klasöre kopyalayabilirsiniz. Öğrenmeyi sıfırlamak için izleyiciyi durdurup dosyayı silin. v0.4.0 geçmişi diske yazmadığı için eski oturumdan aktarılabilecek bir dosya yoktur.

- Dosya şifrelenmez. Uygulama kimliği, WebView2 başlatıcı adı, ölçüm sayısı, ağırlık, art arda zayıf sonuç sayısı ve son güncelleme zamanı içerir. En fazla 2732 bayttır. Herkese açık paylaşmayın.
- Açılışta son 30 günün geçerli profilleri ve uygulamanın kalan bekleme süresi geri yüklenir. Eski işlem kimlikleri ve yarım kalan ölçümler taşınmaz.
- **View.ps1** geri yüklenen profil sayısını gösterir. Okunamayan dosya korunur ve öğrenme o oturumla sınırlı kalır. Yazma başarısız olursa sistem tekrar dener.
- Tüm modlarda izleyici, işlem sayısı düşünce kendi tablosunu sıkıştırıp kullanmadığı tam bellek sayfalarını Windows'a geri verir. Gerektiğinde tablo tekrar büyüyebilir.

## Uygulama bazlı öğrenme

Öğrenme yalnızca **Reclaim.exe** modunda çalışır. Chrome, Edge ve en fazla 32 farklı WebView2 başlatıcısı için ayrı geçmiş tutar. Başlatıcısı belirlenemeyen WebView2 işlemleri küçültülmez. Eski CSV dosyaları korunur.

- Son altı ölçümün en düşük özel fiziksel bellek değeri kullanılır. Kısa süreli sıçramalar öncelik kazandırmaz.
- Başlangıç ağırlığı %50’dir. Beş dakika boyunca gözlenen en küçük düşüş, işlem öncesi belleğe bölünür. İlk geçerli sonuç doğrudan kullanılır. Sonraki ölçümlerde eski ve yeni değerler eşit ağırlık alır.
- Sıralama puanı altı ölçümün minimumu ile en az %10 olan ağırlığın çarpımıdır. Aynı uygulama izleme süresince tekrar seçilmez. Art arda iki sonuç %25’in altında kalırsa uygulama için 30 dakika beklenir. Eksik takiplerden öğrenilmez.
- **View.ps1** seçilen uygulamayı, geçmiş ölçüm sayısını ve puanı gösterir. **at5mKiB** beşinci dakikadaki düşüşü, **minRetainedKiB** takip boyunca korunan en düşük düşüşü gösterir. Windows da kendiliğinden bellek boşaltabilir. Puanı veya tek bir ölçümü kalıcı tasarruf olarak yorumlamayın.

## v0.3.0 ile WebView2

**View.ps1**, WebView2 toplamının altında işlemleri başlatan uygulamaları gösterir. **webview-hosts.csv** içindeki değerler toplama dahildir. İlk WebView2 dışı üst işlem bir aracı olabilir ve aynı süreç birkaç uygulamaya hizmet verebilir. Eşleştirme tek başına sahipliği kanıtlamaz.

Yerel kayıtta izleme listesi dışındaki başlatıcıların dosya adları da bulunur. Dosya yolu, işlem numarası ve komut satırı kaydedilmez. Her turda 256 WebView2 işlemi, 16 seviye ve 32 farklı başlatıcı adı desteklenir. Sınırı aşan, adı desteklenmeyen veya başlangıç zamanı ve üst işlemi doğrulanamayan süreçler **[unresolved]** satırına eklenir.

Sonuçlar için [kontrollü ölçümlere](BENCHMARK.md) bakın.

## v0.2.0 ile bellek analizi

Her işlem için özel bellek taahhüdü ayrı izlenir. Beşer dakikalık altı dönem boyunca her dönemin en düşük değeri bir öncekinden en az 8 MiB yüksekse ve toplam artış 128 MiB’ye ulaşırsa **suspects** sütununda uyarı görünür. Her dönemde en az sekiz örnek gerekir. İzleyici en fazla 256 işlem geçmişini tutar. İşlem yeniden başladığında veya ölçüm arası 65 saniyeyi geçtiğinde geçmiş sıfırlanır. Meşru önbellek büyümesi de uyarı verebilir. Uyarı nedeniyle hiçbir işlem kapatılmaz.

**Reclaim.exe** deneysel ve isteğe bağlıdır. Önce çalışan genel sürümü StopWatch.exe ile durdurun. Bu mod Adaptive özelliklerine ek olarak kullanılabilir RAM 1024 MiB altındayken, 180 saniye boşta kalmış ve en az 2 MiB özel fiziksel bellek kullanan uygun bir yardımcı işlemin çalışma kümesini küçültmeyi dener. Bir turda en fazla bir yardımcı seçilir. Aynı işlem için bekleme süresi 30 dakikadır. Ana uygulamalar, sekmeler ve sonradan eklediğiniz gruplar hedeflenmez.

**dropKiB** ilk düşüşü, **retainedKiB** 60–95 saniye sonra görülen düşüşü, **reboundKiB** geri dönen kısmı gösterir. En az yarısı geri dönerse o işlem aynı izleme geçmişi boyunca tekrar hedeflenmez. Yeniden erişim sırasında gecikme yaşanabilir. Bu işlem ayrılmış sanal belleği azaltmaz. Ölçümleri birbiriyle toplayıp toplam tasarruf olarak yorumlamayın.

Kayıtlar yereldir ve yaklaşık 1 MiB boyutunda yenilenir. Uygulama ağ bağlantısı kurmaz. Kayıt dosyası uygulama adlarını içerdiğinden herkese açık paylaşmayın.

[Ticari olmayan kullanım lisansı](LICENSE) kapsamında kaynak kodunu inceleyebilir, değiştirebilir ve paylaşabilirsiniz. Ticari kullanım ve türevlerden kazanç sağlamak için önceden yazılı izin gerekir.
