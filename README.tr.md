# MemoryWatch Lite

Windows x64 için taşınabilir RAM izleyicisi. Bellek azaldığında hangi uygulamaların fiziksel RAM kullandığını gösterir.

[Son sürümü indir](https://github.com/EzerchE/MemoryWatch-Lite/releases/latest) · [Projeyi destekle](https://buymeacoffee.com/ezerche) · [English](README.md)

## Kullanım

1. ZIP dosyasını hesabınıza ait, yazma izni olan yeni bir klasöre çıkarın. Güncellenmiş Windows 11 22H2 veya üzeri ve x64 Visual C++ çalışma zamanı gerekir. Uygulama imzasızdır. İndirdiğiniz ZIP dosyasının SHA-256 değerini sürüm sayfasındaki değerle karşılaştırın.
2. **MemoryWatchLite.exe** dosyasını yönetici izni vermeden açın. Pencere açılmaz. İlk ölçüm hemen, diğerleri 30 saniyede bir **apps-v5.csv** dosyasına yazılır. Özet için PowerShell üzerinden **View.ps1** çalıştırabilirsiniz.
3. **StopWatch.exe** izleyiciyi kapatır. Kaldırmak için izleyiciyi durdurup klasörü silebilirsiniz. Otomatik başlangıç kaydı eklenmez.

Chrome, Edge, Firefox ve WebView2 ayrı gruplar halinde izlenir. **extra-apps.example.txt** dosyasını **extra-apps.txt** adıyla kopyalayıp her satıra bir programın adını .exe uzantısı olmadan girin. Ardından izleyiciyi yeniden açın. En fazla 12 ek uygulama desteklenir.

## v0.6.0 seçenekleri

**Tray.exe** salt okunur izleyiciyi sistem tepsisi simgesiyle çalıştırır. Tek bir izleme modu seçin. Simgeye gelince kullanılabilir bellek, tıklayınca durum ve çıkış menüsü görünür. Turkuaz normal durumu, kehribar bellek baskısını gösterir. Art arda iki ölçümde kullanılabilir bellek 1024 MiB altında kalırsa sessiz bildirim istenir. Aynı baskı döneminde uyarı tekrarlanmaz ve uyarılar arasında en az 30 dakika geçer. Windows bildirimi engelleyebilir.

**Chrome ve Chromium tabanlı Edge** için eklenti bağımsız çalışır. ZIP dosyasını çıkardıktan sonra **chrome://extensions** veya **edge://extensions** sayfasında izin veriliyorsa geliştirici modunu açın. **Paketlenmemiş öğe yükle** seçeneğiyle **chrome** klasörünü seçin. Diğer Chromium tarayıcılarında aynı API desteği gerekir.

1. Yalnızca yeniden yüklenebilir bir sayfada eklentiyi açın ve **Select this page** düğmesine tıklayın.
2. Aynı pencerede başka bir sekmeye geçin. İki dakika içinde eklentiyi yeniden açın, alan adını doğrulayın ve **Unload selected page** ile onaylayın.
3. Sekmeye dönünce sayfa yeniden yüklenir. Vazgeçmek için **Cancel selection** seçeneğini kullanın.

**Kaydedilmemiş veriler kaybolabilir.** Projeler, görüşmeler, yüklemeler ve devam eden işler için kullanmayın. Eklenti yaygın form ve medya öğelerini, etkin, sabitlenmiş, gruplu ve ses çalan sekmeleri engeller. Her arka plan işini algılayamaz. Otomatik sekme boşaltmaz. Seçim bilgisi tarayıcı oturumunda tutulur. İzleyiciye veri gönderilmez.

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
