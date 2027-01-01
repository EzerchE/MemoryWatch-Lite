# MemoryWatch Lite

Windows x64 için taşınabilir RAM izleyicisi. Bellek azaldığında hangi uygulamaların fiziksel RAM kullandığını gösterir.

[Son sürümü indir](https://github.com/EzerchE/MemoryWatch-Lite/releases/latest) · [Projeyi destekle](https://buymeacoffee.com/ezerche) · [English](README.md)

## Kullanım

1. ZIP dosyasını hesabınıza ait, yazma izni olan yeni bir klasöre çıkarın. Güncellenmiş Windows 11 22H2 veya üzeri ve x64 Visual C++ çalışma zamanı gerekir. Uygulama imzasızdır. İndirdiğiniz ZIP dosyasının SHA-256 değerini sürüm sayfasındaki değerle karşılaştırın.
2. **MemoryWatchLite.exe** dosyasını yönetici izni vermeden açın. Pencere açılmaz. İlk ölçüm hemen, diğerleri 30 saniyede bir **apps-v2.csv** dosyasına yazılır. Özet için PowerShell üzerinden **View.ps1** çalıştırabilirsiniz.
3. **StopWatch.exe** izleyiciyi kapatır. Kaldırmak için izleyiciyi durdurup klasörü silebilirsiniz. Otomatik başlangıç kaydı eklenmez.

Chrome, Edge, Firefox ve WebView2 ayrı gruplar halinde izlenir. **extra-apps.example.txt** dosyasını **extra-apps.txt** adıyla kopyalayıp her satıra bir programın adını .exe uzantısı olmadan girin. Ardından izleyiciyi yeniden açın. En fazla 12 ek uygulama desteklenir.

## Sonuçlar

- **privateWSKiB** bellekteki özel fiziksel sayfaları, **commitKiB** ayrılmış özel belleği gösterir. Bu değerleri toplamayın.
- Kullanılabilir RAM 1024 MiB altına indiğinde baskı başlar, 1536 MiB ve üzerinde sona erer.
- **large_under_pressure** fiziksel RAM'in en az yüzde 10'unu kullanan grubu bellek baskısı sırasında işaretler.
- **growing** yaklaşık beş dakikada 128 MiB veya daha fazla büyümeyi işaretler. Bu tek başına bellek sızıntısı kanıtı değildir.
- **Adaptive.exe** isteğe bağlıdır. Önce varsayılan izleyiciyi kapatın. Bu mod desteklenen tarayıcıların en az 60 saniye boşta kalan çökme raporlama ve depolama yardımcılarının bellek önceliğini baskı sırasında bir kademe düşürebilir. Windows ne kadar bellek boşaltacağına karar verir. Belirli bir tasarruf garanti edilmez.
- İşlem hareketlendiğinde, baskı geçtiğinde veya normal çıkışta öncelik geri yüklenmeye çalışılır. Zorla kapatma durumunda yardımcı işlem kapanana kadar düşük öncelik kalabilir.

## v0.3.0 ile WebView2

**View.ps1**, WebView2 toplamının altında işlemleri başlatan uygulamaları gösterir. **webview-hosts.csv** içindeki değerler toplama dahildir. İlk WebView2 dışı üst işlem bir aracı olabilir ve aynı süreç birkaç uygulamaya hizmet verebilir. Eşleştirme tek başına sahipliği kanıtlamaz.

Yerel kayıtta izleme listesi dışındaki başlatıcıların dosya adları da bulunur. Dosya yolu, işlem numarası ve komut satırı kaydedilmez. Her turda 256 WebView2 işlemi, 16 seviye ve 32 farklı başlatıcı adı desteklenir. Sınırı aşan, adı desteklenmeyen veya başlangıç zamanı ve üst işlemi doğrulanamayan süreçler **[unresolved]** satırına eklenir.

Reclaim, uygun yardımcı işlemler arasından özel fiziksel belleği en yüksek olanı seçer. Sonuçlar için [kontrollü ölçümlere](BENCHMARK.md) bakın.

## v0.2.0 ile bellek analizi

Her işlem için özel bellek taahhüdü ayrı izlenir. Beşer dakikalık altı dönem boyunca her dönemin en düşük değeri bir öncekinden en az 8 MiB yüksekse ve toplam artış 128 MiB’ye ulaşırsa **suspects** sütununda uyarı görünür. Her dönemde en az sekiz örnek gerekir. İzleyici en fazla 256 işlem geçmişini tutar. İşlem yeniden başladığında veya ölçüm arası 65 saniyeyi geçtiğinde geçmiş sıfırlanır. Meşru önbellek büyümesi de uyarı verebilir. Uyarı nedeniyle hiçbir işlem kapatılmaz.

**Reclaim.exe** deneysel ve isteğe bağlıdır. Önce çalışan genel sürümü StopWatch.exe ile durdurun. Bu mod Adaptive özelliklerine ek olarak kullanılabilir RAM 1024 MiB altındayken, 180 saniye boşta kalmış ve en az 2 MiB özel fiziksel bellek kullanan uygun bir yardımcı işlemin çalışma kümesini küçültmeyi dener. Bir turda en fazla bir yardımcı seçilir. Aynı işlem için bekleme süresi 30 dakikadır. Ana uygulamalar, sekmeler ve sonradan eklediğiniz gruplar hedeflenmez.

**dropKiB** ilk düşüşü, **retainedKiB** 60–95 saniye sonra görülen düşüşü, **reboundKiB** geri dönen kısmı gösterir. En az yarısı geri dönerse o işlem aynı izleme geçmişi boyunca tekrar hedeflenmez. Yeniden erişim sırasında gecikme yaşanabilir. Bu işlem ayrılmış sanal belleği azaltmaz. Ölçümleri birbiriyle toplayıp toplam tasarruf olarak yorumlamayın.

Kayıtlar yereldir ve yaklaşık 1 MiB boyutunda yenilenir. Uygulama ağ bağlantısı kurmaz. Kayıt dosyası uygulama adlarını içerdiğinden herkese açık paylaşmayın.

[Ticari olmayan kullanım lisansı](LICENSE) kapsamında kaynak kodunu inceleyebilir, değiştirebilir ve paylaşabilirsiniz. Ticari kullanım ve türevlerden kazanç sağlamak için önceden yazılı izin gerekir.
