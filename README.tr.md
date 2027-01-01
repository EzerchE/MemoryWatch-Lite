# MemoryWatch Lite

Windows x64 için taşınabilir RAM izleyicisi. Bellek azaldığında hangi uygulamaların fiziksel RAM kullandığını gösterir.

[Son sürümü indir](https://github.com/EzerchE/MemoryWatch-Lite/releases/latest) · [Projeyi destekle](https://buymeacoffee.com/ezerche) · [English](README.md)

## Kullanım

1. ZIP dosyasını hesabınıza ait, yazma izni olan yeni bir klasöre çıkarın. Güncellenmiş Windows 11 22H2 veya üzeri ve x64 Visual C++ çalışma zamanı gerekir. Uygulama imzasızdır. İndirdiğiniz ZIP dosyasının SHA-256 değerini sürüm sayfasındaki değerle karşılaştırın.
2. **MemoryWatchLite.exe** dosyasını yönetici izni vermeden açın. Pencere açılmaz. İlk ölçüm hemen, diğerleri 30 saniyede bir **apps.csv** dosyasına yazılır. Özet için PowerShell üzerinden **View.ps1** çalıştırabilirsiniz.
3. **StopWatch.exe** izleyiciyi kapatır. Kaldırmak için izleyiciyi durdurup klasörü silebilirsiniz. Otomatik başlangıç kaydı eklenmez.

Chrome, Edge, Firefox ve WebView2 ayrı gruplar halinde izlenir. **extra-apps.example.txt** dosyasını **extra-apps.txt** adıyla kopyalayıp her satıra bir programın adını .exe uzantısı olmadan girin. Ardından izleyiciyi yeniden açın. En fazla 12 ek uygulama desteklenir.

## Sonuçlar

- **privateWSKiB** bellekteki özel fiziksel sayfaları, **commitKiB** ayrılmış özel belleği gösterir. Bu değerleri toplamayın.
- Kullanılabilir RAM 1024 MiB altına indiğinde baskı başlar, 1536 MiB ve üzerinde sona erer.
- **large_under_pressure** fiziksel RAM'in en az yüzde 10'unu kullanan grubu bellek baskısı sırasında işaretler.
- **growing** yaklaşık beş dakikada 128 MiB veya daha fazla büyümeyi işaretler. Bu tek başına bellek sızıntısı kanıtı değildir.
- **Adaptive.exe** isteğe bağlıdır. Önce varsayılan izleyiciyi kapatın. Bu mod desteklenen tarayıcıların en az 60 saniye boşta kalan çökme raporlama ve depolama yardımcılarının bellek önceliğini baskı sırasında bir kademe düşürebilir. Windows ne kadar bellek boşaltacağına karar verir. Belirli bir tasarruf garanti edilmez.
- İşlem hareketlendiğinde, baskı geçtiğinde veya normal çıkışta öncelik geri yüklenmeye çalışılır. Zorla kapatma durumunda yardımcı işlem kapanana kadar düşük öncelik kalabilir.

Kayıtlar yereldir ve yaklaşık 1 MiB boyutunda yenilenir. Uygulama ağ bağlantısı kurmaz. Kayıt dosyası uygulama adlarını içerdiğinden herkese açık paylaşmayın.

[Ticari olmayan kullanım lisansı](LICENSE) kapsamında kaynak kodunu inceleyebilir, değiştirebilir ve paylaşabilirsiniz. Ticari kullanım ve türevlerden kazanç sağlamak için önceden yazılı izin gerekir.
