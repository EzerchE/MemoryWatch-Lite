# MemoryWatch Lite v0.69.0

MemoryWatch Lite, prizde ve pilde çalışma alışkanlıklarınızı ayrı öğrenen hafif bir Windows yardımcısıdır. Rust ile geliştirilen uygulama, sakin dönemlerde kendi iş yükünü azaltır ve yoğun kullanımda geçici arka plan ayarlarını geri almayı dener.

[Windows x64 indir](https://github.com/EzerchE/MemoryWatch-Lite/releases/latest/download/MemoryWatchLite.exe) · [Geliştirmeyi destekle](https://buymeacoffee.com/ezerche) · [English](https://github.com/EzerchE/MemoryWatch-Lite)

## Otomatik eşik seçimi

**Durum → Ayrıntılar** ön plandaki uygulama için tamamlanan karşılaştırma sayılarını, F1 puanıyla eşik seçilen kategoriyi ve geçerli eşikleri gösterir. İlk sayı bellek artışına, ikinci sayı donmaya aittir. Öğrenme yeniden başlatmadan sonra devam eder.

Motor her kategori için altı eşiği aynı gözlemler üzerinde karşılaştırır. Bellek artışında ilk uygun anda 48–128 MiB aralığını 16 MiB adımlarla değerlendirir. Donma için olağandışı yük altında art arda yavaşlayan 32–79 ms aralığındaki iki yanıt, 15 saniyelik bir karşılaştırma başlatır. İlk yanıt, 32–72 ms arasında 8 ms arayla sıralanan eşiklerden hangilerinin o anda uyarı vereceğini belirler. Bu karşılaştırma mevcut ölçümleri kullanır ve ek müdahale başlatmaz. Sonraki ölçümlerde gerçek bir uyarı çıkabilir.

Her profil ve kategori için son 20 tamamlanmış karşılaştırma tutulur. Seçim için en az iki UTC tarihine yayılan 12 gözlem gerekir. En az üçünde olay gerçekleşmiş, üçünde gerçekleşmemiş olmalıdır. F1 puanı isabet ve yakalama oranlarını birlikte değerlendirir. Eşiğin değişmesi için en az 5 yüzde puanı üstünlük gerekir. Mevcut eşik açık farkla öndeyse korunabilir. Kanıt yetersizken aşağıdaki sekiz sonuçlu ayar kullanılır. Bir kategoride 14 gün boyunca yeni karşılaştırma tamamlanmazsa geçmiş yüklenirken veya ilk geçerli gözlemde o kategorinin karşılaştırmaları sıfırlanır.

Her sonuç için dört bit kullanılır. Geçilen eşik sayısı ve olayın gerçekleşip gerçekleşmediği saklanır. Seçim ve tarih bilgileriyle birlikte 16 profil için toplam 480 bayt eklenir. v0.68.0 puanları korunur. Geçmişteki başarı gelecekte aynı isabeti garanti etmez.

## Uyarılar ne kadar isabetli?

**Durum → Ayrıntılar** bellek artışı ve donma için iki oran gösterir. **İsabet**, değerlendirilen uyarıların ne kadarının gerçekleştiğini gösterir. **Yakalama**, gözlenebilen olayların ne kadarının zamanında haber verildiğini gösterir. Kaçan olay sayısı da görünür. Payda sıfırsa çizgi gösterilir. Değerlendirilen sonuç yoksa satır gizlenir.

- **Bellek artışı** her seride bir kez değerlendirilir. İlk değerlendirme için art arda üç kez en az 8 MiB, toplamda en az 48 MiB artış ve olağan düzeyin hem 48 MiB hem de %10 aşılması gerekir. Aynı grubun bir sonraki tam ölçümünde en az 8 MiB daha artış varsa büyüme sürmüştür. İlk değerlendirmede uyarı verildiyse büyümenin sürmesi isabet, durması yanlış alarm sayılır. Uyarı verilmeden süren büyüme, sonradan uyarı çıksa bile kaçırılmış sayılır. Önbellek de böyle büyüyebilir.
- **Donma** tahmini için 15 saniye içinde doğrulanan bir ön plan takılması aranır. Uyarısız takılma ancak aynı bağlamda önceki 15 saniyede iki başarılı ölçüm varsa kaçırılmış sayılır. Yanlış alarm için süre içinde en az iki başarılı yanıt ve süre sonunda veya sonrasında başarılı bir ölçüm gerekir. Pencere değişimi, bağlam kaybı, uzun ölçüm boşlukları ve yarım kalan gözlemler değerlendirmeyi iptal eder.
- **Kısa vadeli eşik ayarı** her profil ve kategori için son sekiz puanlanmış sonucu kullanır. Yanlış alarmlar kaçan olaylardan her iki fazla olduğunda eşik 16 MiB veya 8 ms yükselir. Kaçan olaylar iki veya daha fazla öndeyse eşik varsayılanın bir adım altına iner. Sınırlar 48–128 MiB ve 32–72 ms’dir. Oransal bellek artışı koşulu ve yavaş pencereler için bağımsız koruma sürer.

Motor mevcut ölçümleri kullanır. Ölçüm aralıkları dışında kalan olaylar gözden kaçabilir. v0.67.0 sonuçları yenileri geldikçe eşik hesabından çıkar. Eski sürümler kaçan olayları kaydetmediği için paneldeki oranlar v0.68.0 ile başlar.

## Uygulama grupları için erken uyarı

**Durum → Ayrıntılar** öğrenilen profil sayısını ve anlık riskleri gösterir. Olası sızıntıda grubun ana işlem kimliğini (PID) ve özel bellek taahhüdündeki artışı görebilirsiniz. Önbellek de bu artışa yol açabilir. MemoryWatch uygulamayı kapatmaz veya belleğini zorla boşaltmaz.

Aynı işlemler 15–45 saniye arayla izlenir. Varsayılan olarak art arda üç kez en az 8 MiB artış, toplamda en az 64 MiB büyüme ve öğrenilen düzeyin hem 64 MiB hem de %10 aşılması aranır. Büyüme görülürse mevcut ölçüm döngüsünde on dakikada bir en fazla 135 saniye ek takip yapılabilir. Yavaş sızıntılar ve ölçüm boşlukları gözden kaçabilir.

Dört ölçümden sonra yoğun bir ön plan grubunda CPU, okuma veya özel yerleşik RAM kullanımı olağanın üzerine çıkarsa ve varsayılan 40–79 ms aralığında art arda iki yanıt giderek yavaşlarsa isteğe bağlı işler 15 saniyeye kadar bekletilebilir. Uzun gecikme ve donma korumaları ayrıca çalışır.

Geçmişte 16 yerel profil için toplam 1.056 bayt ayrılır. Her profil dosya yolundan, grup boyutu sınıfından ve ön plan durumundan türetilmiş şifresiz bir kimlik, gün, ölçüm sayısı ve ortalama kaynak değerlerini içerir. Bilinen yollar kimlikle eşleştirilebilir. Yükleme sırasında 14 günlük ve daha eski profiller atlanır. İşlem kimlikleri, artış serileri ve yanıt süreleri yalnızca RAM’de kalır.

## Uygulamanın toplam yükü ne kadar?

**Durum → Ayrıntılar** son taramada ön planda görülen işlem grubunu gösterir. Böyle bir grup yoksa özel yerleşik belleği en yüksek grup gösterilir. Satırda uygulama adı, işlem sayısı, özel RAM, CPU, en yoğun GPU motoru ve saniyedeki okuma miktarı bulunur. CPU yüzdesi tek mantıksal işlemciye göre hesaplandığından %100’ü aşabilir. Çizgi GPU verisinin bulunmadığını belirtir. İlk ölçümde, işlemler açılıp kapanırken veya erişim engellendiğinde sonuç kısmi olabilir.

Açılış ve sorun taramalarında aynı Windows oturumunda en fazla 16 üst işlem bağlantısı izlenir. İşlemlerin oluşturulma sırası ve çalıştırılabilir dosya yollarının özetleri kontrol edilir. Bağımsız açılan örnekler ayrı kalır. Aynı dosyayı kullanan tarayıcı ve Electron işlem ağaçları bu şekilde gruplanabilir. WebView2 alt işlemleri farklı bir dosya kullanan ana uygulamaya da bağlanabilir. Eksik üst işlemler veya genel amaçlı başlatıcılar grubu bölebilir. GPU kullanımları her motor içinde toplanır ve en yüksek motor toplamı gösterilir.

Tanınan grup üyeleri taramadan sonra 45 saniyeye kadar tekil öncelik değişikliklerinden korunur. CPU ve RAM birlikte zorlandığında ön plan grubunun yükü, diğer uygun uygulamalardaki doğrulanmış müdahalelerin sırasını etkiler. Ön planda doğrulanmış bir donma veya art arda en az 80 ms süren iki yanıt, mevcut denetim döngüsünde tarama isteği oluşturur. Yoğun kaynak kullanan ön plan grubu yavaş yanıt verdiğinde isteğe bağlı keşif ve uygulama müdahaleleri bekletilir. En fazla 30 ms süren iki yanıt, pencere değişimi veya zaman aşımı yavaşlık sinyalini temizler. Grup üyeliği yalnızca RAM’de tutulur.

## Hangi uygulama yük oluşturuyor?

Sürekli baskı sırasında **Durum → Ayrıntılar**, etkilenen her kaynak için öne çıkan bir işlem veya hizmet gösterebilir. İzleyici, işlem kimliğiyle oluşturulma zamanını eşleştirir ve ölçümlerin ağırlıklı ortalamasını izler. Bir sinyalin öne çıkması için art arda 15–45 saniyelik iki aralıkta da eşiği geçmesi gerekir. Puanlar 45 saniye sonra geçerliliğini yitirir. Yüksek kaynak kullanan bir uygulama koruma altında olabilir.

| Sinyal | İki aralıkta da gereken en düşük değer |
|---|---|
| CPU | Tek mantıksal işlemcinin %25’i |
| GPU | İşlemin ölçülen en yoğun GPU motorunda %10 |
| Okuma G/Ç | Sistem biriminde baskı varken işlem başına 1 MiB/sn okuma |
| RAM | 8 MiB adımlarla ölçülen 64 MiB özel yerleşik bellek |

İşlem okumaları önbellek ve ağ erişimlerini de içerebilir. Fiziksel disk yükünü tek başına kanıtlamaz. Her tarama en fazla 384 erişilebilir işlem kaydını kapsar. Güncel yük eğilimleri RAM’de tutulur. Doğrulanmış müdahale sonuçları mevcut yerel geçmişte korunur.

CPU ve RAM birlikte zorlandığında izleyici uygun işlemci ve bellek müdahalelerini karşılaştırır. Aynı güç kaynağında geçmişte doğrulanan faydayı güncel uygulama yüküne göre ağırlıklandırır. Sürekli GPU veya okuma etkinliği gösteren işlem korunur. Sistem genelinde GPU veya disk baskısı varsa uygulama müdahalelerine ara verilir. Ön plan koruması, hariç tutmalar, boşta olma denetimleri ve otomatik geri alma geçerlidir. Güvenli bir seçenek yoksa hiçbir uygulamanın ayarı değiştirilmez.

## Hangi kaynak zorlanıyor?

**Durum → Ayrıntılar** bölümünde CPU yükünü, ölçülen en yoğun GPU motorunu ve sürekli baskı görülen kaynakları görebilirsiniz. CPU, GPU, disk ve RAM aynı anda listelenebilir. Çizgi, ölçümün henüz hazır olmadığını veya sayaca erişilemediğini gösterir. Tek başına yüksek kullanım bir uygulamanın yavaşlama nedenini kanıtlamaz.

Mevcut enerji denetimi art arda iki aralıkta en az %85 CPU, %90 GPU veya cihazın bellek rezervine düşen kullanılabilir RAM arar. Windows düşük bellek sinyali anında dikkate alınır. Sistem biriminde art arda iki yavaş okuma aralığı veya tekrarlanan yüksek sayfalama maliyeti disk korumasını etkinleştirebilir. Yazma yükü ölçülmez. Rust motoru ek sensör uygulaması gerektirmeden [Windows GPU Engine sayaçlarını](https://learn.microsoft.com/en-us/windows/win32/direct3dtools/pix/articles/timing-captures/pix-timing-captures) okur. Her motor için eşleşen işlem sürelerini 15–45 saniyelik aralıklarda toplar. Kısa sıçramalar ile yeni başlayan veya sonlanan işlemler gözden kaçabilir. Çok büyük veya desteklenmeyen sayaç kümeleri atlanır.

Sürekli baskıda izleyici, optimizasyon açıksa kendisi için EcoQoS ister ve isteğe bağlı uygulama keşfine ara verir. CPU ve RAM müdahalelerinde uygunluk, hariç tutma ve geri alma denetimleri korunur. Yeni arka plan denemeleri bekletilir. GPU veya disk baskısı varsa uygulamalardaki geçici değişikliklerin geri alınması istenir ve yenileri durdurulur. GPU frekansı, fanlar, depolama ayarları ve güç planı değiştirilmez.

## EcoQoS doğal soğumaya ek fayda sağladı mı?

Sekiz saniyelik ısı müdahalesi tamamlanırsa MemoryWatch Lite ilk ölçümden 90–270 saniye sonra, mevcut bekleme süresi içinde benzer bir aralık arar. Aynı küçültülmüş işlemi salt okunur erişimle bir kez gözlemler. Otomatik QoS ayarını değiştirmez. Windows ısı koruması açık kalır.

**Durum → Ayrıntılar** eşleşme yokken ham değişimi gösterir. Eşleşme bulunduğunda sıcaklık, ortalama CPU frekansı ve ön plandaki pencerenin yanıt süresi için müdahaleli değişimden müdahalesiz değişimi çıkarır. Her iki aralıkta da sıcaklık 2 °C düşerse net fark sıfırdır. Yanıt süresinde pozitif fark yavaşlama anlamına gelir. Frekans ölçümü müdahaleyi içeren aralığı kapsar. Bu karşılaştırma tek başına neden sonuç ilişkisini kanıtlamaz.

Güç kaynağı, Windows ısı bölgesi ve ön plandaki pencere aynı olmalıdır. Başlangıç farkları sıcaklıkta 2 °C, frekansta %10, sistem yükünde 10 yüzde puanı, işlem yükünde tek mantıksal işlemcinin 20 yüzde puanı ve ortalama yanıt süresinde 15 ms ile sınırlıdır. İki ölçüm aralığı da 15–30 saniye sürer ve aralarındaki süre farkı en fazla dört saniyedir. Ön planda donma doğrulanırsa ölçüm erken sonlanır.

Temkin düzeyinin azalması için hem ham hem net soğuma en az 2 °C olmalıdır. Her iki ölçütte de frekans kaybı en fazla %5, yanıttaki yavaşlama en fazla 10 ms olabilir. Sıcaklığın 2 °C artması, frekansın %15’ten fazla düşmesi veya yanıtın en az 30 ms yavaşlaması temkin düzeyini hemen artırabilir. Aynı olumsuzluk iki kez sayılmaz. Olumlu, belirsiz ve olumsuz eşleşmelerin puan etkisi sırasıyla −1, +1 ve +2 kademedir. En kısa bekleme süreleri 5, 15, 60, 120 ve 240 dakikadır.

Mevcut yerel geçmişe 288 bayt eklenir. Tanınan her uygulama için sonuç sayıları, temkin düzeyi ve son değerlendirme zamanı priz ve pil için ayrı saklanır. Bu bilgiler yeniden başlatmada korunur ve 14 gün yeni değerlendirme olmazsa geçerliliğini yitirir. Bekleyen karşılaştırmalar, işlem ve pencere kimlikleri yalnızca bellekte tutulur. Öğrenme geçmişi temizlendiğinde bu puanlar da silinir.

## Isınmaya hangi uygulama katkıda bulunuyor olabilir?

Windows bir ısı bölgesi ölçerken termal kısıtlama bildirirse veya bölge 85 °C’ye ulaşırsa **Durum → Ayrıntılar** sürekli CPU kullanan en belirgin adayı gösterebilir. Yüzde, tek mantıksal işlemciye göredir. Art arda iki ölçüm aralığının her birinde en az %25 kullanım gerekir. Her aralık 15–45 saniyedir. Ekran kartı, soğutma, ortam sıcaklığı ve başka işlemler de ısınmaya katkıda bulunabilir. Harici sensörlerin değerleri bilgi amaçlıdır.

Geçici EcoQoS için uygulamanın tanınması, küçültülmüş olması ve aynı güç kaynağında geçmiş CPU müdahalelerinden fayda görmüş olması gerekir. Her iki aralıkta da en az %50 kullanım aranır. İki saniyelik ek kontrolde bu yük sürmeli ve yeni G/Ç işlemi olmamalıdır. Hizmetler, bilinmeyen uygulamalar ve korunan işler kapsam dışıdır. Denetim başarısız olursa müdahale yapılmaz. Isı motoru işlemci öncelik sınıfına, bellek önceliğine, fanlara ve Windows güç ayarlarına dokunmaz.

Sekiz saniye sonunda veya bir kontrol başarısız olduğunda geri alma istenir. Dışarıdan değiştirilen ayarlar korunur. Geri alma başarısız olursa uygulama çalıştığı sürece tekrar dener. Beklenmedik kapanma geri almayı kesintiye uğratabilir. Yeni ısı denemesi için en az beş dakika beklenir. **Ayarlar** üzerinden arka plan optimizasyonunu kapatabilir veya uygulamaları hariç tutabilirsiniz. Geçmiş CPU faydası sıcaklığın düşeceğini garanti etmez.

## Ertelemeden önce karşılaştırma

**Durum → Ayrıntılar** ekranında ısı uyarılarının isabet oranı ve temkinli bir alt sınır görünür. Örneğin tek uyarı doğru çıksa bile %100 isabetin alt sınırı yalnızca %20 olur. Henüz sonuçlanmış uyarı yoksa yüzde gösterilmez. Alt sınır geçmişe dayanır ve anlık aşırı ısınma olasılığını göstermez.

Yük ve frekans birlikte düştüğünde uygulama hemen uyarmakla bir ölçüm beklemeyi karşılaştırır. Öğrenirken erken uyarıyı korur. Erteleme için aynı ısı bölgesi ve güç profilinde art arda sekiz olumlu karşılaştırma gerekir. Risk tekrarlanırsa, sıcaklık 85 °C’ye ulaşırsa veya Windows aynı bölgede ısı kısıtlaması bildirirse erteleme aleyhine puan verilir. Erteleme sonrası bir olay kaçırılırsa ilgili profil bellekte kaldığı sürece o oturumda tekrar erteleme yapılmaz.

Isı korumasında izleyici kendi yükünü azaltır ve isteğe bağlı uygulama taramasına ara verir. Windows’un bildirdiği ısı kısıtlamaları ve 85 °C koruması için karşılaştırma beklenmez. [Testler ve sınırlar](BENCHMARK.md)

## Cihaza göre ısınma tahmini

**Durum** ekranı ısınma tahminini ve Windows’un bildirdiği etkin ısı kısıtlamasını ayrı gösterir. **Ayrıntılar** bölümünde geçerli tahmin eşiğini, gözlenen olayları, isabetleri, yanlış alarmları ve kaçan olayları görebilirsiniz. İsabet yüzdesi, değerlendirilen uyarıların kaçında 60 saniye içinde ısı kısıtlaması görüldüğünü belirtir. Henüz sonuçlanmış bir uyarı yoksa yüzde gösterilmez.

Uygulama priz ve pil için ayrı öğrenir. Aynı bölgede üç uygun kısıtlama başlangıcı gözlendiğinde bu sıcaklıkların ortalamasını kullanır. Kaçırılan olaylar uyarıyı erkene çeker. Yanlış alarmlar hassasiyeti azaltır. Tahmin eşiği 65–85 °C aralığında kalır. Bağımsız 85 °C koruması devam eder.

Öğrenme için aynı bölgenin Windows sayaçları eşleşmelidir. Belirsiz veya kesintiye uğrayan ölçümler başarı sayılmaz. Risk halinde izleyici kendi iş yükünü azaltır. Fan eğrileri, işlemci sınırları ve güç planı değişmez. Bir ısı bölgesi birden fazla bileşeni kapsayabilir. Tahmin eşiği üreticinin donanım güvenlik sınırını göstermez.

Isı profilleri yerel geçmişte 80 bayt tutar. Priz ve pil için en fazla ikişer bölgenin özetleri saklanır. Eski geçmiş otomatik okunur. Öğrenmeyi durdurup geçmişi temizleyerek kayıtları silebilirsiniz.

## Bileşen sıcaklıkları

Windows ısı bölgesi yoksa ana ekranda sırasıyla CPU, GPU, anakart G/Ç veya SSD arasından ilk geçerli veri kendi adıyla gösterilir. Ayrıntılar tüm grupları listeler. Çizgi veri alınamadığını belirtir. CPU ölçümü yoksa [Core Temp](https://www.alcpu.com/CoreTemp/developers.html) çalışırken paylaşımlı belleği erişilebilirse en sıcak çekirdek gösterilebilir. Sınıra kalan sıcaklık farkı modu desteklenmez. GPU-Z açıksa paylaşımlı bellekten GPU sıcaklığı da alınabilir. HWiNFO desteği daha fazla GPU adını ve Fahrenheit ölçümlerini kapsar. MemoryWatch Lite bu araçları kendiliğinden kurmaz. Windows ısı bölgesi yoksa bileşenler bilgi amaçlı gösterilir ve bölge tahmini yapılamaz.

**Durum → Ayrıntılar** bölümünde CPU, GPU, SSD ve anakart G/Ç sensörleri için en yüksek geçerli sıcaklığı ve kaynağını görebilirsiniz. **—** güvenilir veri alınamadığını gösterir. TZ01 gibi belirsiz bölgeler ayrı kalır. Anakart grubunda işlemci soketi veya voltaj regülatörü de bulunabilir.

- **Win** ekran sürücüsünden ve Windows’un kurulu olduğu SSD’den veri alır. **bölge** yalnızca bileşen adı açıkça belirtilmişse görünür.
- **HWiNFO** günlük dosyası gerektirmez. HWiNFO kullanıyorsanız ayarlarından **Shared Memory Support** seçeneğini açın. İzleyici yerel [SM2 arayüzünü](https://www.hwinfo.com/forum/threads/shared-memory-interface-v2.1032/) otomatik algılar. Windows ölçümleri için HWiNFO gerekmez. Ek uygulama kendi kaynaklarını tüketir.
- **LHM** isteğe bağlıdır. [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases/tag/v0.9.6) aynı oturumda çalışıyorsa ve günlük kayıt açıksa uygulama yerel sabit diskte EXE’nin yanındaki bugüne ait numarasız CSV dosyasına bakar. Kayıt aralığını bir dakikanın altında tutun. Numaralı oturum kayıtları desteklenmez. Günlük tutmak ek disk yazımı gerektirir ve diğer uygulama ayrıca kaynak tüketir.
- MemoryWatch Lite kayıt başlatmaz, sensör sürücüsü kurmaz ve web sunucusu açmaz. Bu değerler bilgi amaçlıdır. Isı koruması Windows ısı bölgelerine göre çalışır. [Teknik ayrıntılar](COMPRESSION.md#component-readings)

## Hangi kontrol ne kadar işlemci kullanıyor?

**Durum → Ayrıntılar**, izleme iş parçacığının CPU maliyetini bin döngü cinsinden gösterir. Bağlam ve bağımlılık denetimleri, uygulama keşfi, servis raporunun son ölçümü ve ısı sorguları ayrı izlenir. Sıfır, henüz geçerli ölçüm alınmadığını belirtir. Maliyeti yüksek bir denetim art arda yeni bulgu üretmezse izleyici bazı rutin işlemleri erteleyebilir. Yeni risk işaretleri önceliklidir. Ek iş parçacığı, zamanlayıcı veya günlük kullanılmaz.

Windows güç durumu değiştiğinde veya uyku modundan döndüğünde uygulama rutin denetimi öne çeker ve sonraki enerji ölçümünde ısı kaynağını yeniden arar. Pencere geçişleri ve bellek baskısı bildirimleri etkin kalır. [Yöntem ve Windows kaynakları](COMPRESSION.md) · [Ölçümler](BENCHMARK.md)

## Otomatik kontrol aralıkları

Üç hızlı pencere yanıtından sonra risk işareti yoksa rutin kontrol aralığı dört saniyeye çıkabilir. Beş hızlı yanıttan sonra disk de sakinse izleyici bir tam analiz yerine kısa bir bellek ve işlemci kontrolü yapabilir. Tam analiz normalde sekiz saniye içinde tekrarlanır. İki boşta kontrolden sonra bekleme 15 saniyeye çıkabilir. İzlenecek işlem yoksa ve art arda aday bulunamazsa uygulama keşif aralığı 30 saniyeden önce 60, sonra 120 saniyeye çıkar.

Ön plandaki pencere veya Windows bellek baskısı durumu değiştiğinde bir sonraki rutin kontrol en geç iki saniye sonrasına çekilir. Bekleyen takılma doğrulamaları ve öncelikleri geri yükleme süreleri bağımsızdır. **Durum → Ayrıntılar** geçerli etkin ve boşta kontrol ayarlarını gösterir. İki ölçüm arasındaki kısa takılmalar gözden kaçabilir. Oturum sayaçları ek zamanlayıcı, hizmet veya kalıcı kayıt gerektirmez. [Ölçümler ve sınırlar](BENCHMARK.md)

## Normal bellek önceliğini korumak faydalı mı?

Rust izleyici, aynı güç kaynağında aynı uygulamaya iki dönüşü karşılaştırabilir. Geçici öncelik düşürme işlemi tamamlanıp geri alındıktan sonra dönüşü ölçer. Sonraki uygun denemede önceliği normal bırakabilir. Bellek koşulları, deneme sonundan dönüşe kadar geçen süre ve yanıt ölçümünün zamanlaması benzerse iki dönüşü değerlendirir. **Durum → Ayrıntılar** son eşleşmedeki pencere yanıt sürelerini gösterir.

Normal öncelikte yanıt en az 16 ms daha hızlıysa ve işlem okumalarıyla sayfa hataları belirlenen sınırlar içinde kalırsa izleyici aynı uygulama ve güç kaynağı için bellek önceliğini bir gün korur. Art arda ikinci olumlu sonuçta koruma yedi güne çıkar. Nötr veya olumsuz sonuç seriyi sıfırlar. Bu karşılaştırma tek başına öncelik düşürme yetkisi vermez. Eşleşme günler sürebilir. [Ölçüm yöntemi](COMPRESSION.md)

## Sık dönülen uygulamaların belleğini koruma

İzleyici olağan disk okuma gecikmesini, tahmini sayfalama maliyetini ve en fazla 24 uygulamanın dönüş alışkanlıklarını hatırlar. Yüksek sayfalama maliyetiyle çakışan yavaş dönüşler tekrarlanırsa beklenen dönüşün üç dakika öncesinden üç dakika sonrasına kadar uygulamanın bellek önceliğini düşürmekten kaçınır. **Durum → Ayrıntılar** bölümünde yüklenen disk profili ve varsa koruma adayı gösterilir. Hangi sayfaların RAM’de kalacağına Windows karar verir. İzleyici dosyaları önceden okumaz veya belleğe kilitlemez.

Özetler yerel geçmişe 204 bayt ekler. Aynı RAM kapasitesi sınıfında mevcut kayıt düzeni kullanılır. Son kaydın üzerinden yedi gün geçince kanıt ağırlığı yarıya iner. 14 gün boyunca kayıt yapılmazsa yeni özetler kullanılmaz. Uygulamayı yeni oturumda tekrar kullanıp arka plana almanız gerekir. Öğrenmeyi kapatmak geçmişi siler.

## Müdahale zamanı ve sanal bellek

**Durum → Ayrıntılar** artık Windows biriminin ortalama okuma gecikmesini, öğrenilen olağan değeri, sistem genelinde saniyede okunan sayfa sayısını ve tahmini sayfalama maliyetini gösterir. Üst üste iki yüksek ölçüm RAM önceliği müdahalesi için gereken boşta kalma süresini en fazla 60 saniye artırabilir. Tahmin, belleğe eşlenen dosyaları ve diğer sürücülerdeki okumaları da içerebilir. [Yöntem ve sınırlar](COMPRESSION.md)

**Durum → Ayrıntılar** bölümünde Windows verileri okunabildiğinde sistemin bellek taahhüdü yüzdesi, kalan taahhüt kapasitesi, disk belleği dosyasının kullanımı ve boyutu ile RAM ve işlemci için ek bekleme süreleri görünür. Taahhüt, Windows’un sistem genelinde ayırmayı garanti ettiği bellektir. Disk belleği kullanımı ayrı ölçülür ve SSD aktarım hızını göstermez.

Ön plandaki pencere yavaş yanıt verdiğinde uygulamanın boşta kalması gereken süre en fazla 60 saniye uzar. Sıkıştırma yükü bellek denemeleri için buna en fazla 60 saniye daha ekleyebilir. Aday seçimi sırasında ve deneme boyunca süreler yeniden kontrol edilir. Doğrulanmış takılmadan sonra veya sistem taahhüt oranı %95’e ulaştığında yeni öğrenme denemeleri bekletilir. Mevcut korumalar geçerlidir. İzleyici disk belleği boyutunu ve güç planını değiştirmez, sayfaları zorla diske taşımaz, Windows’u yeniden başlatmaz.

İşlem taramaları artık 384 kayıtlık tek bir tablo kullanır. Sıkıştırma sayacı normalde bir ek sayfa ayırır ve bellek bütçesi yetmezse örneği atlayabilir. [Tasarım, ölçümler ve ilgili projeler](COMPRESSION.md)
## Tahmin hatalarından öğrenme

İzleyici her uygulama için sonraki uygulamaya ilişkin son sekiz tahmini modeli güncellemeden önce değerlendirir. En az dört sonuçta doğruluk %50’nin altına düşerse tahmin RAM planında kullanılmaz. Her yeni hatada eski geçişlerin ağırlığı yarıya iner. Tahminler arka planda sınanmaya devam eder ve güven toparlandığında yeniden kullanılır. Bu sırada olası sonraki uygulama korunur. Dönüş zamanı tahmini saparsa koruma aralığı ölçülen hataya göre her iki yönde en fazla 120 saniyeye kadar genişler.

**Durum → Ayrıntılar** yeterli ölçüm olduğunda son tahminlerin doğruluğunu ve dönüş zamanındaki sapmayı gösterir. Windows sıkıştırma CPU yükü doğrudan işlem sorgusu yapılamadığında da okunabilir. İzleyici mevcut kontroller sırasında sınırlı bir geçici tampon kullanır, yalnızca sıkıştırma işlemine ait ölçümü tutar ve tamponu serbest bırakır. Bellek bütçesi yetmezse örnek atlanır. Yönetici izni, ek hizmet veya sürekli sorgulama gerekmez. [Yöntem ve sınırlar](COMPRESSION.md)
## Bellek müdahalesi ne zaman ertelenir?

Önceliği düşürmek uygulamaya dönüşü yavaşlatabilir. İzleyici her uygulamadan genellikle ne kadar süre uzak kaldığınızı öğrenir. Dönüşte ilk uygun pencere yanıtını ölçer. Dönüş tahminine göre koruma en az iki gözlemden sonra başlar. Daha yüksek RAM tüketimi bekleniyorsa veya sıkıştırma maliyeti yükselmişse koruma süresi uzar. Bu sinyaller bellek müdahalesini engelleyebilir veya sonlandırabilir. Müdahale başlatma izni vermez ve güvenlik kontrollerini atlamaz.

**Durum → Ayrıntılar** yerel sayaç güncellemesinin süresini ve Windows bellek sıkıştırma işleminin CPU yükünü ayrı gösterir. Windows için aynı sürece ait iki okunabilir ölçüm gerekir. Veri eksikse veya güncelliğini yitirmişse kullanılamadığı belirtilir. Dönüş ölçümü ilk beş saniye içinde pencereye gönderilen bir mesajın yanıt süresidir. Saat çözünürlüğü nedeniyle sıfır görülebilir. Uygulamanın tamamen hazır olma süresini ölçmez.

Dönüş sürelerinin özeti saklanır. Pencere bilgileri ve bekleyen ölçümler oturumla birlikte silinir. Mevcut uygulama geçişleri, pencere kontrolleri ve tanılama taramaları kullanılır. Ek zamanlayıcı, hizmet veya işlem yoktur. [Yöntem ve eşikler](COMPRESSION.md) · [Canlı ölçümler](BENCHMARK.md)

## Otomatik müdahale ne zaman yapılır?

Tekrarlanan müdahaleler için doğrulanmış fayda gerekir. Aynı uygulama ve kaynak türü (işlemci veya bellek) için son 14 gün içinde aynı güç kaynağında en az iki ayrı UTC gününde olumlu karşılaştırma ve başarılı geri dönüş gerekir. Son denemenin dönüşü de başarılı olmalıdır. Bu dönemde etkisiz veya olumsuz dönüş günü bulunmamalıdır. Kısa vadeli net puanın en az iki olması, sistem yükünün sürmesi ve mevcut güvenlik kontrollerinin geçilmesi gerekir. Son deneme belirsiz kalırsa veya dönüş ölçülemezse otomatik tekrar durur. Geçmiş sonuçlar ileride kazancı garanti etmez.

**Ayarlar → Otomatik öğrenme denemeleri** izleme ve otomatik optimizasyon etkinken varsayılan olarak açıktır. Yalnız doğrulanmış müdahaleleri kullanmak için kapatabilirsiniz. Tercihiniz kaydedilir. Yeni profiller onay penceresi açılmadan sınanabilir. İzleyici oturumu başına tüm uygulamalar için toplam iki deneme vardır. Aralarında en az 30 dakika beklenir. Ayarı kapatıp açmak sayacı sıfırlamaz. Durum paneli kalan hakkı gösterir. İzleyici yeniden başladığında yeni oturum başlar.

Deneme için sistem yükü sürmeli, uygun uygulama küçültülmüş olmalı, güç verisi güncel olmalı ve ağ uç noktası denetimi geçilmelidir. Açılış gözlemi, sıcaklık veya pil koruması sürerken deneme yapılmaz. Kontrol döneminde takılma görülmemeli ve sayfa hatası artışı 64’ü aşmamalıdır. Bellek için değişim 1 MiB altında olmalıdır. İşlemci için ortalaması en az 32 ms olan en az üç yanıt gerekir. Kayıtlı ancak doğrulanmamış uygulama ve kaynak türü başına UTC gününde en fazla bir deneme yapılır. Son 14 günde bir olumsuz veya iki etkisiz dönüş günü denemeyi engeller. Son kısa vadeli sonuç olumsuzsa profil süresi dolana kadar deneme yapılmaz. Hariç tutmalar, iş yükü koruması ve geri alma kuralları geçerlidir.

## Kayıpsız model sıkıştırması

Rust izleyici uygulama geçiş sayaçlarını 576 bayt yerine 168 baytta saklar. Gerektiğinde tek satır açılır. Model içinde 408 bayt kazanılır. Windows’un bellek sıkıştırma ayarları ve diğer uygulamaların bellek içeriği değiştirilmez. [Tasarım, alternatifler ve kaynaklar](COMPRESSION.md)

Prizdeki onay pile aktarılmaz. Diğer güç kaynağındaki ilk başarılı sonuç o kaynak türü için olumlu geçmişi yeniden başlatır. v0.44 kayıtlarından bekleme süreleri, olumsuz sonuçlar ve sayaçlar korunur. Önceki olumlu günlerin güç kaynağı bilinmediği için yeniden doğrulama gerekir. Ek zamanlayıcı, servis veya profil alanı gerekmez. İzleyicinin kendi enerji yönetimi bağımsızdır.

## Öncelik değişikliği işe yaradı mı?

**Durum** paneli aynı çalışan uygulamada art arda iki dönemi karşılaştırır. İlk 15 saniyelik boşta kalma kontrolünden sonra öncelik 10 saniye boyunca değiştirilmez. Uygulama hâlâ uygunsa geçici öncelik değişikliği en fazla 10 saniye denenir. Ek arka plan işlemi veya düzenli tarama gerekmez.

- **RAM düşüşü** deneme sırasında özel yerleşik bellekteki azalmadır. **Eğilime göre fark** hesaplanırken müdahalesiz dönemdeki düşüş süreye göre düzeltilerek çıkarılır. İki dönemde de 2 MiB azalma varsa düzeltilmiş kazanç sıfırdır. Olumlu puan için ilk bekleme dönemindeki eğilim de en az 1 MiB aşılmalıdır.
- **Kontrol → deneme** ön plandaki pencerenin ortalama yanıt sürelerini gösterir. Pozitif süre farkı daha hızlı, negatif fark daha yavaş yanıt anlamına gelir. Bu ölçüm tuşa basma ile görüntünün değişmesi arasındaki gecikmeyi ölçmez.
- Ölçüm sırası sabittir. Yakın zamanlı gözlemler iş yükündeki bazı farklılıkları azaltır ancak neden sonuç ilişkisini kanıtlamaz. Sonuç, mevcut geri dönüş denetimlerine ve uygulama profillerine aktarılır. Ham örnekler profilde saklanmaz.

## Uygulamaya dönünce ne ölçülüyor?

**Durum** paneli ilk sonucu ve dönüş kontrolünü ayrı gösterir. Aynı çalışan pencereye 3–30 dakika sonra döndüğünüzde RAM kazancının korunması, özel yerleşik belleğin ilk ölçümden en az 1 MiB düşük kalması demektir. İşlemcide sorunsuz dönüş, ilk iyileşmenin ardından pencerenin takılma algılanmadan yanıt verdiğini gösterir. Kalıcı CPU tasarrufunu kanıtlamaz.

Her UTC müdahale gününün ölçülebilen en olumsuz dönüşü sayılır.

Yeni biçim mevcut 272 baytlık günlük kayıt alanını kullanır. Eski sürümler yeni biçimi okuyamaz.

## Son müdahale ve profil kapasitesi

**Durum** paneli son arka plan denemesinin uygulamasını, nedenini ve sonucunu gösterir. Bellek baskısında uygulamanın özel yerleşik RAM değerleri, yüksek işlemci yükünde ön plandaki pencerenin ortalama yanıt süresi karşılaştırılır. Ok işaretinin solunda müdahale öncesi, sağında müdahale sırasındaki ölçüm bulunur. Yetersiz veri, iyileşme olarak sayılmaz. Kısa karşılaştırma kalıcı kazancı kanıtlamaz. Bu özet yalnızca mevcut oturumda tutulur.

**Dinamik profiller** kullanılan kayıt sayısını ve hedef kapasiteyi gösterir. Windows’un gördüğü toplam RAM 6 GiB altındaysa 4–8, 6 GiB ile 12 GiB arasındaysa 6–12, 12 GiB veya üzerindeyse 8–16 profil kullanılır. Son yedi günde sonuç kaydedilen farklı dinamik uygulama sayısına iki boş yer eklenir ve hedef bu sınırlar içinde tutulur. Geçmiş yüklenirken ve kaydedilirken en eski uygun profiller önce çıkarılır. Bekleme süresindeki kayıtlar korunur. 18 yerleşik profil ve aynı anda izlenen sekiz dinamik aday sınırı değişmez.

## Keşfedilen uygulamaların kalıcı profilleri

**Durum → Ayrıntılar** bölümündeki **Dinamik** sayacı, sonucu kaydedilmiş ve henüz süresi dolmamış uygulamaları gösterir. İzleyici en fazla 16 ek uygulama için işlemci ve bellek denemelerini ayrı öğrenir. Sonuçlar yeni oturumda sıralamayı ve bekleme süresini etkileyebilir. Tek başına kayıtlı profil bir müdahaleye izin vermez.

Uygulama, uygun bir adayın dosya yolunu, disk ve dosya kimliğini, boyutunu, oluşturulma ve son yazma zamanını kullanarak 16 baytlık bir özet üretir. Dosyanın içeriğini okumaz. Deneme öncesinde kimliği yeniden kontrol eder. Kimlik doğrulanamazsa denemeyi atlar. Aynı adlı farklı kurulumlar veya bir güncelleme sonrasında değişen dosyalar eski puanı kullanmaz. Bu özet bir kimlik eşleştirme aracıdır ve dosyanın güvenilirliğini kanıtlamaz.

Dinamik bölüm 576 bayt, buna ait günlük sonuçlar 128 bayt yer kaplar. Yeni alanlarda ad, yol ve işlem kimliği saklanmaz. Özet ve sayaçlar yerel hesapta kalır. Her kaynak türünün sonucu 30 gün sonra geçersiz olur. Tüm uygun profiller bekleme süresindeyse yeni aday bekler. Tekil hariç tutmalar oturumluk, grup tercihi kalıcıdır. Öğrenmeyi kapatmak profilleri siler.

## Açılış aşamaları ve kalıcı uygulama profilleri

**Durum → Ayrıntılar** otomatik açılışta ilk dakika ile 2–5. dakikaların işlemci ortalamalarını örnek geldikçe ayrı gösterir. Yavaş açılış devam ederken yalnızca aynı kaynak türünde son 45 saniye içinde öne çıkmış, hizmet olmadığı doğrulanmış bir işlem geçici öncelik denemesi için değerlendirilebilir. Bu aşamada en fazla bir deneme yapılır. Sistem baskısı, küçültülmüş pencere, boşta kalma, ağ ve diğer güvenlik denetimleri geçerlidir. Motor başlangıç kayıtlarını veya Windows hizmetlerini kendiliğinden değiştirmez.

Kimliği doğrulanan 18 yerleşik uygulama için işlemci ve bellek sonuçları ayrı saklanır. Sıralama avantajı yukarıdaki günlük dönüş kurallarına bağlıdır. Değişiklik görülmezse 1–4 saat, olumsuz sonuçta 6–24 saat beklenir. Olumlu sonuçta en az 15 dakika, belirsiz sonuçta en az 30 dakika beklenir. Diğer korumalar bu süreleri uzatabilir. Doğrulanmış olumsuz geri dönüşler de hesaba katılır.

Yerleşik profiller 288 bayt, bunlara ait günlük sonuçlar 144 bayt kullanır. Her kayıt son denemenin dakika bilgisini, sonucunu ve sınırlı sayaçları içerir. 30 gün kullanılmayan kayıtlar geçersiz olur. İşlem kimliği, dosya yolu ve keşfedilen uygulama adları bu profillere yazılmaz. Öğrenmeyi kapatmak geçmişi temizler. Önceki sürüm geçmişi taşınır ancak eski sürümler yeni kayıt biçimini okuyamaz.

## Tekrarlayan yükte ne yapılır?

**Durum → Ayrıntılar** bölümünde tekrarlar, denemeler ve sonuçları görünür. **Ayarlar → Otomatik optimizasyon** açıkken aynı işlem 30 dakika içinde aynı türden iki ayrı yüksek yük olayında yeniden öne çıkarsa motor onu güvenli adaylar arasında önceliklendirir. Tek bir uzun olay yalnızca bir kez sayılır. İşlemci ve bellek ayrı izlenir. Bu kural yalnızca uzun süren işlemci yükü ve bellek baskısı içindir. Tek başına yavaş açılış veya hizmet adı bu işlemi başlatmaz.

Son gözlem en fazla iki dakika geçerlidir. Sistem baskısı sürmeli, işlem kimliği ve başlama zamanı eşleşmeli, uygulama küçültülmüş ve yeterince uzun süre kullanılmamış olmalıdır. Mevcut korumalar ve 15 saniyelik etkinlik denetimi geçerlidir. Tekrara dayalı denemelerde ağ uç noktaları ayrıca denetlenir. Motor, uygun adayda en fazla 10 saniyeliğine EcoQoS ve işlemci önceliği veya bellek önceliği ayarı dener. Etkinliğe dönüşte ayarları geri almayı dener. Uygulamaları sonlandırmaz ve hizmetleri değiştirmez.

Önceki ölçüm ile deneme karşılaştırılır. İyileşen sonuç adayın puanını artırır. Yeni denemeden önce en az 15 dakika, belirsiz sonuçta 30 dakika, değişiklik yoksa bir saat, kötüleşmede altı saat beklenir. Diğer güvenlik kuralları beklemeyi uzatabilir. Tekrar bilgisi oturuma özeldir, en fazla 12 işlem ve belirti eşleşmesi tutulur. İzlemeyi durdurmak veya uygulamayı yeniden açmak bu geçici bilgiyi temizler.

## Yükle ilişkili işlemler ve hizmetler

**Durum → Ayrıntılar** ekranı yavaş açılışta ve uzun süren işlemci veya bellek baskısında olası adayları gösterir. Otomatik açılış ölçümü sırasında, işlemci yükü %85’e ulaştığında veya Windows bellek baskısı bildirdiğinde en fazla 384 erişilebilir işlem okunur. Yeni zamanlayıcı yoktur. Tek bir kısa takılma taramayı tetiklemez.

İşlem kimliği ve oluşturulma zamanı eşleşmelidir. İki ardışık aralığın her birinde tek mantıksal çekirdeğin en az %25’ini kullanan veya özel yerleşik belleği her aralıkta en az 16 MiB büyüyen işlemler değerlendirilir. Her belirti için iki aralığın daha düşük değerine göre en güçlü aday gösterilir. Tek bir hizmete ayrılan işlemde Windows hizmet adı, paylaşılan işlemde yalnızca işlem adı gösterilir.

Yükün aynı ana denk gelmesi sorunun nedenini kanıtlamaz. Sürekli yüksek ama sabit bellek kullanımı, erişilemeyen işlemler ve kısa olaylar gözden kaçabilir. İsimler diske yazılmaz. Adaylar on dakika sonra gizlenir. Öğrenme durdurulduğunda bilgiler temizlenir. Bu gözlemler tek başına öncelik değişikliği için yeterli değildir.

## Açılış normalden yavaş mı?

**Durum → Ayrıntılar** ekranında izleyicinin otomatik başlamasından itibaren yükün sakinleşme süresini görebilirsiniz. İki ardışık aralıkta CPU yükünün en fazla %40 olması ve Windows bellek baskısı görülmemesi gerekir. Bu süre BIOS veya Windows önyükleme süresini kapsamaz. Oturum açar açmaz başlattığınız yoğun işler de süreyi uzatabilir.

Priz ve pil için son 30 gün içindeki en yeni beş geçerli süre ayrı saklanır. En az üç önceki açılış varsa yeni süre ortanca değeri hem 30 saniye hem de %50 aştığında panelde uyarı görünür. Sonuç tek başına sorumlu uygulamayı belirlemez veya açılış ayarlarını değiştirmez.

Elle açılış, güç kaynağı değişimi, eksik ölçüm, 45 saniyeyi aşan örnek arası ve beş dakika içinde sakinleşmeyen yük yeni örnek olarak kaydedilmez. Geçmiş kaydına toplam 40 bayt eklenir. Sadece UTC gün numarası ve süre saklanır. Öğrenmeyi kapatmak geçmişi temizler. Önceki sürümün uyumlu kayıtları korunur. Eski sürümler yeni kayıt biçimini okuyamaz.

## Açılış yükü ve sürekli anormallikler

**Durum → Ayrıntılar** ekranı, Windows oturum açılışında otomatik çalışan izleyicinin ilk beş dakikasını özetler. En yüksek örneklenmiş işlemci yükünü, en düşük kullanılabilir RAM miktarını ve bellek baskısı görülen örnek sayısını gösterir. İzleyicinin başlamasından önceki süreyi ölçmez. Elle başlatmada açılış verisi gösterilmez.

Oturum boyunca üç ardışık ölçümde en az %85 işlemci yükü veya Windows bellek baskısı ayrı ayrı birer olay sayılır. Devam eden yük tek olaydır. 45 saniyeyi aşan ölçüm arası seriyi keser. Yüksek kullanım, tek başına arıza veya kötü amaçlı yazılım kanıtı değildir. Sayaçlar yalnızca bellekte tutulur. İzleme durduğunda veya uygulama yeniden açıldığında sıfırlanır. Bu özellik uygulama kapatmaz ve hizmet ayarlarına dokunmaz.

## Durum paneli

Simgeye sol tıklayın veya sağ tık menüsünden **Durum** seçin. **D** ayrıntıları açar, **Esc** paneli kapatır. Kurulumdaki dil düğmesini, **Ayarlar** menüsünü veya paneldeki **L** tuşunu kullanın. İlk seçim Windows diline ve bölgesine bağlıdır. Tercihiniz kullanıcı hesabınızda kaydedilir ve menü, panel, raporlar, kurulum, bildirimler ve güncelleme iletilerine uygulanır. Windows’un kendi düğmeleri sistem dilinde kalabilir.

Kırmızı kritik durumu, turuncu dikkat gerektiren durumu, gri henüz ölçülemeyen durumu, yeşil normal durumu belirtir. En önemli satır üstte yer alır. Bellek baskısı Windows sinyaline dayanır. Panel uygulanan önlemi, bekleyen ölçümü veya yalnızca izleme yapıldığını açıklar. Örneğin ısı korumasında izleyici kendi kontrollerini seyrekleştirir. Fanları yönetmez. Ek zamanlayıcı, tarayıcı veya sürekli çizim işlemi yoktur.

## Priz ve pil profilleri

Motor her güç kaynağı için CPU yükünü ve uygulama geçiş hızını ayrı öğrenir. Dört geçerli etkin aralıktan sonra son kullanıma ağırlık verir. Kaynak geçişinde ve uzun aralarda karşılaştırma sıfırlanır. Beklenmedik yoğunlukta izleyici geçici arka plan önceliklerini geri yüklemeyi dener ve yenilerini erteler. Boşta kontrol aralığı hem prizde hem pilde 15 saniyeye çıkabilir. Bekleyen takılma doğrulamaları korunur. Uygulama yeniden açıldığında profiller geri yüklenir. Kullanıma hazır profil geri yüklendiğinde panel başlığının altında görünür. **Ayrıntılar** ekranı iki profilin yüklenme durumunu ve örnek sayılarını gösterir. Geçmişe erişilemiyorsa panel yalnızca oturum boyunca öğrenildiğini bildirir.

Sakin moda geçmek için uygulama değişmeden iki düşük yük aralığı gerekir. Boştayken bir aralık yeterlidir. İzleyici kendi iş parçacıkları için işlem düzeyinde EcoQoS isteyebilir. Etkin kullanımda olağan 2 saniyelik takılma kontrolü sakin modda prizde 3, pilde 4 saniyeye çıkar. Rutin hizmet taramaları 15 dakika yerine sırasıyla 20 ve 30 dakikada bir yapılır. Uygulama değişimi sakin modu sonlandırır. Prizde daha küçük yük artışları performans korumasını tetikleyebilir. Windows güç planı değişmez.

Her profil mevcut yerel kayda sekiz bayt ekler. Ortalama CPU yükü, 15 saniye başına ortalama uygulama geçişi, örnek ağırlığı (en fazla 12), son öğrenme günü ve ayrılmış bir bayt saklanır. İlk ve dördüncü örnekte, sonrasında yaklaşık beş dakikada bir ve normal çıkışta değişiklikler kaydedilir. Ani kapanışta son kayıttan sonraki değişiklikler kaybolabilir. Her profil son kullanımından 30 UTC günü sonra bağımsız olarak geçerliliğini yitirir. RAM kapasite sınıfı değişirse veya alanlar geçersizse eski profil kullanılmaz. Anlık sıcaklık, güç tüketimi ve geçici önlemler geri yüklenmez. **Uygulama geçişlerini öğren** kapatıldığında iki profil de geçmişle birlikte silinir.

## VPN ve uzak erişim

**Durum → Ayrıntılar** bölümünde VPN ve uzak erişim için etkinlik sayıları ile geçici koruma durumu görünür. Örneğin Dosya Gezgini üzerinden bir ağ paylaşımına erişirken VPN penceresini açmanız gerekmez. Motor etkin kullanım sırasında 20–45 saniye arayla aldığı iki örneği karşılaştırır. Tanınan tünelin veya iki ölçümde de uzak erişim bağlantısı görülen arabirimin toplam trafiği en az 64 KiB, her yönde en az 1 KiB artarsa kendi uyguladığı arka plan önceliklerini geri yüklemeyi dener ve yeni değişiklikleri 45 saniye erteler. Etkinlik sürerse süre yenilenir.

- Windows bağlantı tablolarından en fazla 12 yerleşik IPv4 veya IPv6 TCP oturumuna ait çıkış arabirimi sorgulanır. SSH, SMB, NFS, RDP, VNC ve WinRM için standart hedef portları kontrol edilir. PPP, tünel türleri ve Tailscale, WireGuard gibi bilinen adlar VPN belirtisi sayılır.
- Uygulamaya özel koruma için aynı işlem kimliği, arabirim ve servis portu tekrar görülmeli, ayrıca izlenen işlemin okuma veya yazma sayacı artmalıdır. Tek başına VPN trafiği başlangıç geçmişini değiştirmez.
- Sayaçlar arabirim genelindedir. Başka trafik veya dosya erişimi de korumayı tetikleyebilir. Bu yöntem belirli bir dosya aktarımını kanıtlamaz. Küçük aktarımlar, özel portlar ve örnekler arasındaki kısa oturumlar kaçabilir. UDP trafiği tünel sayaçlarına yansıyabilir ancak UDP üzerinden uygulama eşleştirilmez. Paket içeriği okunmaz, adres ve portlar diske yazılmaz. Ağ ayarları değişmez.

## Pil ve sıcaklık

**Durum → Ayrıntılar** altında varsa cihazın pil tüketimi (W), Windows’un bildirdiği en sıcak bölge (°C) ve geçerli çalışma durumu görünür. Bu değerler tüm cihazın pil tüketimini ve bir ısı bölgesini gösterir. Uygulamanın tüketimini veya işlemci çekirdeğinin sıcaklığını göstermez. Pil yoksa pil verisi kullanılmaz. Uygulama önce yüksek hassasiyetli, ardından tam kelvin bildiren standart Windows sayacını dener. Oturum boyunca çalışan kaynağı hatırlar ve veri kesilirse diğerini dener. **Windows ısı bölgesi yok** ifadesi geçerli ölçüm alınmadığını gösterir. Beş dakika sonra, tekrarlayan maliyetli hatalarda ise 15 dakika sonra tekrar dener. Güç bildirimi bu beklemeyi sıfırlar. Her iki sayaç da ürün yazılımı ve sürücü desteğine bağlıdır. Ek sürücü, üretici yardımcı programı veya yönetici yetkisi gerekmez.

- Oturum boyunca etkin ve boşta pil tüketimi, ayrıca prizde ve pilde sıcaklık ayrı öğrenilir. En erken 15 saniyede bir mevcut kontroller kullanılır. Dört ölçümden sonra art arda iki yüksek değer gerekir. Yüksek tüketim eşiği olağan değerin en az %25 ve en az 1,5 W üstüdür. Isı eşiği olağanın 6 °C üstü ve en az 55 °C’dir. 85 °C’de doğrudan önlem alınır. Bunlar uygulamanın çalışma eşikleridir.
- **Otomatik optimizasyon** açıkken pilde veya tasarruf durumunda izleyici kendi işlemi için Windows EcoQoS ister. Dışarıdan ayarlanan önceliği korur. Pil %20 veya altındaysa, Windows düşük pil veya tasarruf bildirirse, tüketim ya da sıcaklık yükselirse izleyici denetimleri seyrekleştirir. Varsayılan boşta denetim aralığı prizde 5, pilde 10, tasarrufta 15 saniyedir. Tasarrufta normal servis inceleme aralığı 30 dakikaya çıkar. Daha seyrek denetim kısa takılmaları kaçırabilir.
- Öğrenme durdurulunca enerji izleme de durur. Yeni model verileri diske yazılmaz. Güç planı, şarj sınırı, fan, işlemci sınırları ve servis ayarları değiştirilmez.

## Oyun, toplantı ve derleme koruması

**Durum → Ayrıntılar** mevcut ipuçlarını gösterir. Özel tam ekran Direct3D olası oyun, diğer tam ekran uygulamalar ayrı bir kategori olarak görünür. Uyumlu iletişim uygulamalarının pencere sınıfları, tam ekran durumu ve tarayıcı veya iletişim uygulamasında Windows sunum modu olası toplantı sinyalleridir. Mikrofon, kamera, başlık, tuş ve sekme içeriği okunmaz. Kenarlıksız oyunlar ve tarayıcı toplantıları kaçabilir. Bu ipuçları kesin tanı koymaz.

Kullanıcı etkinken aynı oturumda çalışan bilinen derleyici ve derleme araçları en sık 12 saniyede bir kontrol edilir. Etkin araç işareti korumayı geçici olarak uzatır. Kısa derlemeler kaçabilir, bekleyen bir araç da korumayı tetikleyebilir. Koruma arka plan önceliklerini geri alır ve yeni müdahaleleri erteler. Olası oyun, toplantı, sunum ve tam ekran sırasında CPU bildirimleri de bastırılır.

## Bellek ve disk tahmini

- **RAM risk ~15s** kullanılabilir fiziksel bellek eğilimini ve Windows’un ayırabileceği kalan bellek kapasitesini değerlendirir. İki ardışık düşüş gerekir. Fiziksel bellek tahmini uygulama türüne göre öğrenilir. Kapasite uyarısı için fiziksel bellek de sınırlı olmalıdır.
- **Disk load likely** Windows birimindeki toplam okuma ve yazma hızının iki aralıkta yüksek kaldığını ve sonraki aralıkta da yüksek beklendiğini belirtir. Başarısız tahminler eşiği artırır. **Disk n/a** geçerli veri olmadığını belirtir. Diğer diskler ve tek tek dosyalar izlenmez.
- Etkin kullanımda mevcut kontroller en erken dört saniyede bir örnek sağlar. Dokuz saniyeden eski tahminler geçersizdir. Tahminler başka uygulamalara müdahale izni vermez. Yeni zamanlayıcı, kalıcı kayıt veya yönetici yetkisi gerekmez.

## Tek dosya, iki çalışma biçimi

Eski sürüm açıksa menüsünden çıkın. **MemoryWatchLite.exe** dosyasını yazılabilir bir klasöre indirip yönetici izni vermeden açın. Windows 11 22H2 veya üzeri, x64 ve Visual C++ x64 çalışma zamanı gerekir. İlk EXE'nin Authenticode imzası yoktur. SHA-256 değerini sürüm notlarıyla karşılaştırın.

- **Taşınabilir** dosyanın bulunduğu klasörde çalışır ve başlangıç kaydı oluşturmaz. İndirilen dosyayı elle açtığınızda tercih yeniden sorulur.
- **Bu kullanıcı için kur** dosyayı %LOCALAPPDATA%\MemoryWatchLite Desktop klasörüne kopyalar ve kurulu sürümü çalıştırır. İsterseniz **Oturum açılınca başlat ve otomatik güncelle** kutusunu işaretleyin. Kurulu kopya doğrudan açılır.
- **Ayarlar** menüsünde başlangıç, öğrenme, CPU uyarıları, bellek önceliği ve arka plan uygulaması ayarları vardır. Taşınabilir kullanımdan otomatik başlangıca geçmek için **Kur ve oturum açıldığında başlat** seçeneğini kullanın. Başlangıç tercihi kalıcıdır. Öğrenmeyi durdurma kalıcıdır. CPU uyarı ayarı oturum içindir.
- **Ayarlar** altında servis incelemesi, başlangıç önerileri, About ve License bulunur. Sağ tık menüsü geçici öncelik değişikliklerini geri almayı dener.
- Özeti silmek için kaldırmadan önce **Uygulama geçişlerini öğren** seçimini kaldırın. Kaldırmak için kurulu kopyada otomatik başlatmayı kapatın, **Çıkış** ile çıkın ve kurulu EXE'yi silin. Kurulum mevcut dosyaların üzerine yazmaz. Tanınan eski başlangıç kaydı yalnızca onayınızla değiştirilir.

## Otomatik ve elle güncelleme

Kurulu kopya için **Oturum açıldığında başlat** açıksa **Oturum açıldığında otomatik güncelle** varsayılan olarak açıktır. Eski sürümün tanınan başlangıç kaydı v0.20 ilk kez çalışınca güncellenir. Sonraki oturum açılışında MemoryWatch başladıktan yaklaşık 90 saniye sonra GitHub bir kez kontrol edilir. Daha yeni ve doğrulanmış bir sürüm varsa ek onay olmadan yüklenir. Yalnızca MemoryWatch yeniden başlar. **Ayarlar → Oturum açıldığında otomatik güncelle** ile kapatabilirsiniz. Windows başlangıcını kapatıp yeniden açmak otomatik güncellemeyi yeniden etkinleştirir.

Taşınabilir kullanımda ve elle açılışta otomatik kontrol yapılmaz. **Güncellemeleri denetle ve yükle** elle kontrol eder. v0.12 ve öncesinden bir kez elle geçin. Eski sürüm v0.69.0’a geçerken kendi güncelleyicisini kullanır. Bundan sonra aynı EXE kısa süreli bir Rust işlemi olarak Windows WinHTTP ve CNG ile GitHub bildirimini, imzayı, SHA-256 özetini ve EXE sürümünü doğrular. Güncel sürümde yalnızca küçük bildirim indirilir. Otomatik kontrol sessizdir. Çevrimdışıysanız bir sonraki oturumda tekrar denenir. Uygulama güncellemek için PowerShell çalıştırmaz.

Doğrulama başarısızsa güncelleme yapılmaz. Yeni sürüm başlatılamazsa veya açılışta kapanırsa yardımcı işlem eski sürüme dönmeyi dener. Açılış doğrulanamazsa yedek EXE'nin yanında kalır. Elle geri yüklemeden önce Live'ı kapatın. Sürekli çalışan güncelleme servisi veya zamanlanmış görev yoktur.

## Servis etkinliği
**Ayarlar → Ölçülemeyen işlemleri incele (yönetici, 20 sn)** yalnızca normal ölçüm bazı servis işlemlerini okuyamadığında görünür. İsterseniz Windows onayıyla yaklaşık 20 saniyelik ayrı bir inceleme başlatın. Önceki normal ölçümle karşılaştırın. İşlem sayısı zamanla değişebilir. İki 10 saniyelik aralıkta da en yüksek asgari CPU yükünü gösteren işlem öne çıkar. Her iki aralıkta bir mantıksal çekirdeğin en az %20’sini kullanıyorsa yavaşlama tekrarlandığında inceleyin. Paylaşılan işlemlerde kaynak tüketimi tek bir servise yüklenemez. Korumalı işlemler okunamayabilir. Rapor kapanınca yetki sona erer. Servisler, izleyici ve güncelleyici değişmez. Geçici rapor ve güncelleme işlemleri 1–2 MiB sürekli özel RAM hedefinin dışındadır.

### Sonuçlardan öğrenme

**Durum → Ayrıntılar → Before / during** bölümünde iyileşen, değişmeyen, kötüleşen ve atlanan karşılaştırmaların sayısını görebilirsiniz. Aynı işlemde 15 saniyelik ilk kontrolden sonra 10’ar saniyelik iki dönem karşılaştırılır. Kesinti, pencere veya güç kaynağı değişimi, CPU yükünde 15 yüzde puanını aşan fark veya dönem sürelerinde 1,5 saniyeyi aşan fark ölçümü geçersiz kılar. Kontrol döneminde boş RAM değişimi için sınır toplam RAM’in %2,5’idir ve 64–512 MiB aralığında tutulur.

- Bellek önceliğinde özel yerleşik belleğin en az 1 MiB azalması ve düşüşün önceki eğilimi aynı süre için en az 1 MiB aşması gerekir. Sistemin kullanılabilir belleği de azalmamalıdır.
- EcoQoS ve CPU önceliğinde her iki dönemde en az üçer pencere yanıtı aranır. Yük en az %60 iken ön plandaki pencerenin ortalama yanıt süresinde 32 ms veya daha fazla düşüş olumlu işarettir. Takılma, yanıtta belirgin yavaşlama veya sayfa hatalarında sıçrama olumsuz sayılabilir. Bu gözlemler tek başına nedensellik göstermez.
- Aynı uygulama penceresine 30 dakika içinde dönerseniz ilk 8 saniyedeki yanıtlar değerlendirilir. Takılma 6, bir dakika içinde hızlı dönüş 2 puan ekler. Diğer dönüşlerde iki yanıt doğrulandığında olumsuz sonuç 3, her iki nötr sonuç 1 puan ekler. Olumlu sonuç ancak en az üç dakika sonra sorunsuz dönüşte 1 puan düşürür. Dönüş yoksa puan düşmez.
- Her puan beklemeyi 30 saniye uzatır (en fazla 15 puan). 18 yerleşik profilin dönüş alışkanlıkları ve müdahale türüne özel risk puanları yerel olarak saklanır.

### 14 günlük geri dönüş sonuçları

**Durum → Ayrıntılar → 14d returns** son 14 UTC gününde, müdahaleden 3–30 dakika sonra aynı pencereye ve aynı işlem örneğine yapılan doğrulanmış dönüşleri sayar. İlk 8 saniyede takılma doğrulanırsa veya en az iki yanıt alınıp dönüşten itibaren en az iki saniye geçerse bir sonuç kaydedilebilir. Bekleyen gözlemin üzerine aynı uygulama için yeni bir müdahale yazılmaz.

- **RAM kept** ilk karşılaştırma olumluysa ve özel yerleşik bellek dönüşte hâlâ müdahale öncesinden en az 1 MiB düşükse artar. **Rebound** bu farkın eşik altına düştüğünü gösterir. Motor bu durumda risk puanını azaltmaz.
- **CPU clean** ilk yanıt ölçümü iyileşen ve dönüşte yanıt veren uygulamaları gösterir. CPU kazancının sürekli olduğunu göstermez. **Flat** nötr, **adverse** olumsuz sonuçları, **skipped** ise değerlendirilemeyen dönüşleri sayar. Hiç dönülmeyen veya yarıda kesilen gözlemler toplamın dışındadır.
- Günlük sekiz sayaç 112 bayt tutar. Her biri günde en fazla 255 olay sayar. Eski 864 baytlık kayıt okunur ve sonraki kayıtta yeni biçime geçilir. Eski sürümler yeni biçimi okuyamaz. İşlem kimlikleri ve ham ölçümler kalıcı olarak kaydedilmez. Ek zamanlayıcı veya arka plan işlemi yoktur.


**Ayarlar → Hizmet etkinliği** ekranı öğrenme açıkken yaklaşık 35 saniye sonra hazır olur. İlk ölçüm 20. saniyede başlar. Motor normalde yaklaşık 15 dakikada bir 15 saniye arayla iki ölçüm alır. İşlem kimliğini ve başlangıç zamanını eşleştirir. Ortak işlemler bir kez sayılır. Özel bellek taahhüdü ve CPU süresi ölçülebilen işlemleri kapsar. Bunlar geri kazanılabilir RAM ve sistem CPU yüzdesi değildir.

CPU sayaçları okunamayan servisler için de doğrudan bağımlılıklar ayrı sorgulanır. En fazla 256 servis, ad uzunluğu 80 UTF-16 biriminden kısaysa, mevcut kontroller sırasında en fazla 12 servislik gruplar halinde incelenir. Ekranda tamamlanan sorgu sayısı ve ön koşulu veya etkin bağımlısı olan servis sayısı gösterilir. Bağımlılık görünmemesi servis durdurma gerekçesi sayılmaz.

En çok CPU süresi kullanan işlem için okuma ve yazma miktarı, bir örnek servis, o servisin doğrudan ön koşul sayısı ve etkin bağımlı servis sayısı gösterilir. Paylaşılan işlemlerin tüketimi tek bir servise yüklenmez. Erişim kısıtları nedeniyle bazı servisler görünmeyebilir. Motor servisleri durdurmaz veya yapılandırmaz. Otomatik öncelik değişikliğinden önce görünen servis işlemlerini ayrıca korur. Öğrenmeyi durdurmak servis örneklemesini durdurur. Otomatik güncelleme ayrı bir tercihtir.

## Başlangıç önerileri

**Ayarlar** altında yalnızca en güçlü aday gösterilir. Öneriyi seçip onaylarsanız Windows başlangıç ayarları açılır. Uygulamanın etkin olup olmadığını ve indirme, eşitleme veya ses gibi arka plan işlerini kontrol edin. MemoryWatch hiçbir başlangıç girdisini kendiliğinden devre dışı bırakmaz.

**Ayarlar → Başlangıcı sadeleştir** altında önerilen uygulama için **Disable** seçeneğini kullanın. Uygulama adını, komutu ve parametrelerini kontrol edip onaylayın. Yalnızca ilgili kullanıcı Run kaydı kaldırılır. Açık uygulama çalışmaya devam eder. Bu işlem Windows servislerine veya zamanlanmış görevlere dokunmaz.

**Restore** ile geri alabilmek için komut ve parametreleri HKCU\Software\MemoryWatchLite\StartupUndo altında yerel olarak açık metin halinde saklanır. Öğrenmeyi durdurmak bu yedeği silmez. Geri yükleme sırasında komutu tekrar kontrol edin. Değişmiş bir kayıt algılanırsa işlem durur. Geri yükleme sonrasında Windows'un başlangıç ayarları geçerlidir. Uygulama başlangıç kaydını kendisi yeniden oluşturabilir.

Steam, Spotify, Epic Games Launcher, GOG Galaxy, Battle.net ve EA Desktop için tanınan kullanıcı Run kayıtları değerlendirilir. Etkin kullanım sırasında eşleşmeler yaklaşık beş dakikada bir yenilenir. Geçerli oturumda kayıtlı yolla eşleşen tek bir işlem gerekir. Uygulamanın gerçekten oturum açılırken başlatıldığını kesin olarak belirleyemeyiz.

- Bir günün sayılması için en az 20 ön plan gözlemi ve ilk gözlemden itibaren en az 15 dakika gerekir. Son 14 UTC gününde bugün dahil en az 7 ayrı yüksek maliyetli gün ve doğrudan veya dolaylı kullanıma dair hiç kayıt olmamalıdır.
- Son üç ardışık 30–45 saniyelik aralığın her birinde özel yerleşik bellek en az fiziksel RAM'in 1/64'ü (96–384 MiB arası) veya CPU kullanımı tek bir mantıksal işlemcinin en az %5'i olmalıdır. Aynı ölçüt üç aralık boyunca yüksek kalmalıdır. Uzun örnekleme boşlukları seriyi sıfırlar. En son geçerli ölçüm 45 saniye içinde yapılmış olmalıdır.
- Örneğin 8 GiB RAM’li bir cihazda CPU tüketimi düşük, 8 MiB kullanan bir uygulama elenir. Sürekli 256 MiB kullanan bir uygulama, diğer koşullar sağlanırsa değerlendirilir. Uygulamanın simge durumunda olması kendi başına avantaj ya da dezavantaj değildir.
- Adaylar kendi eşiklerine oranla en yüksek sürekli yüklerine göre sıralanır. Eşitlikte daha fazla yüksek maliyetli gün tercih edilir. En fazla bir öneri gösterilir. Rakamlar ölçülen alt sınırları gösterir. Başlangıçtan kaldırmak aynı miktarda tasarruf sağlama garantisi vermez.

### Dolaylı kullanım belirtileri

**Durum → Ayrıntılar → Indirect use** korunan ilişkilerin ve oturumdaki toplam ağ sinyallerinin sayısını gösterir. Motor, desteklenen başlangıç istemcileri ile izlenen arka plan uygulamalarının ön plandaki işlemin üst işlemi olup olmadığını kontrol eder. Ayrıca sakin bir arka plan işleminin aynı uygulamaya iki ayrı geçişte etkinleşmesini arar. Geçişler arasında 15 saniye ile 30 dakika bulunmalıdır. İşlemci süresinde en az 60 ms veya okuma ve yazma toplamında 128 KiB artış sinyal sayılır.

Ön plandaki uygulama izlenen istemciyle doğrudan veya ikisinin de bağlandığı tek bir Windows servisi üzerinden iletişim kurabilir. Motor, IPv4 ve IPv6 geri döngü bağlantılarının iki ucunu en erken 20 saniye arayla eşleştirir. Aracı servis çalışıyor ve kendine ait bir işlemde olmalıdır. 20–45 saniye arayla aynı ilişki görülmeli ve ilgili tüm işlemlerin toplam okuma veya yazma trafiği artmalıdır. Odak değişince ölçüm sıfırlanır.

İşlem sayaçları dosya erişimini de kapsar. Boşta bekleyen bir bağlantı sırasında başka işlemlerden kaynaklanan trafik yanlış sinyal üretebilir. Motor paket içeriğini okumaz, adresleri veya portları kaydetmez. En fazla 32 işlem çifti tutulur. Yerel eşleştirme eksik tabloları, paylaşılan servisleri, UDP ve uzak bağlantıları kapsamaz. Tanınan VPN istemcileri ayrıca korunur.

Bu sinyaller nedensellik kanıtı değildir. Yalnızca müdahaleyi azaltmak için kullanılır. İlgili arka plan işlemi 30 dakika boyunca öncelik değişikliğinden korunur. Desteklenen başlangıç istemcisinde o gün için dolaylı kullanım işaretlenir. Kısa etkinlikler, farklı bir servis üzerinden yapılan işlemler ve örnekler arasındaki ilişkiler kaçabilir.

## Bir uygulama kısa süreliğine yanıt vermediğinde

**Durum → Ayrıntılar** menüsünde oturumdaki olay sayısını, biliniyorsa son uygulamanın adını, tespitin üzerinden geçen saniyeyi, olası etkenleri ve o anki kullanılabilir RAM'i görebilirsiniz. **Busy UI** pencerenin iş parçacığının bir mantıksal işlemcinin en az %80'ini kullandığını, **High CPU** sistem yükünün en az %85 olduğunu, **Low RAM** ise aşağıdaki %5 bellek eşiğine ulaşıldığını gösterir. Birden fazla etken birlikte görülebilir. **Unclear** yeterli veri olmadığını veya ölçülen değerlerin eşikleri aşmadığını belirtir. Bu işaretler tek başına kesin nedeni göstermez.

**Uygulama geçişlerini öğren** açıkken etkin kullanımda iki ila dört saniyede bir ön plandaki pencereye [Windows WM_NULL iletisi](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendmessagetimeoutw) gönderilir. Aynı pencere 300 ms arayla yapılan iki kontrolde de 180 ms içinde yanıt vermezse tek olay sayılır. 20 saniye giriş olmadığında son giriş zamanı 5–15 saniyede bir kontrol edilir. Öğrenmeyi kapatmak sonucu siler ve kontrolleri durdurur. Giriş içeriği ve pencere başlıkları okunmaz, olaylar dosyaya yazılmaz.

İki kontrol arasındaki çok kısa gecikmeler, tarayıcı yanıt verirken tek bir sekmenin donması ve erişilemeyen pencerelerdeki sorunlar gözden kaçabilir. Yanıt kontrolü uygulama önceliğini değiştirmez. Tarayıcılar otomatik optimizasyon kapsamı dışındadır.

## Öğrenen performans uyarıları

Öğrenme açıkken sekiz geçerli uygulama geçiş aralığıyla sistemin normal CPU yükü öğrenilir. En az 15 saniyeyi kapsayan art arda üç aralıkta yük hem %85'e ulaşır hem de öğrenilen ortalamayı en az 20 yüzde puanı geçerse uyarı verilir. CPU uyarıları arasında en az 30 dakika vardır. Bellek baskısında CPU uyarıları susturulur ve simge sarıya döner. Baskı doğrulandığında uygun uygulamalar otomatik denetlenir ve ayar açıksa izleyicinin kendi bellek önceliği geçici olarak düşürülür. Bellek bildirimi gösterilmez, tıklama gerekmez. Windows bildirimleri engelleyebilir.

Menüde ortalamayı ve olağandışı dönem sayısını görebilirsiniz. Uygulama geçişi yoksa yüksek yük fark edilmeyebilir. Uyarı belirli bir uygulamayı suçlamaz ve çalışan işlemleri değiştirmez.

## Otomatik arka plan optimizasyonu

**Ayarlar → Otomatik optimizasyon** başlangıçta açıktır. **Ayarlar → Hariç tutulan uygulamalar** altında **Keşfedilen diğer tüm uygulamalar** seçeneğini işaretlerseniz yalnızca yerleşik profiller değerlendirilir. Yanında **(session)** yazan bir uygulamayı işaretlemek o işlem adını bu izleyici oturumunda korur. Hariç tutma öncelik değişiklikleri içindir. Öğrenme ayrı bir ayardır.

### Küçültülmüş uygulamaların keşfi

Öğrenme ve otomatik optimizasyon açıkken, kullanıcı etkinken mevcut denetimlerden yararlanarak en sık 30 saniyede bir en fazla 16 farklı küçültülmüş işlemi değerlendirir. **Durum → Ayrıntılar** son taramadaki sayıları gösterir. **Minimized** incelenen işlemleri, **supported** ilk güvenlik denetimlerini geçenleri, **idle** keşif yoluyla uzun süreli hareketsizliği doğrulananları sayar. Bu sayılar uygulanan müdahaleleri göstermez.

- Yerleşik profillerde önceden küçültülmüş uygulamanın aynı pencere ve işlemle en az iki dakika görünmesi, CPU süresi ve giriş çıkış sayaçlarının değişmemesi gerekir. 45 saniyeyi aşan boşlukta kanıt sıfırlanır. Bu yoldan yalnızca bellek önceliği değerlendirilebilir. Bellek müdahalesi için en az 16 MiB özel yerleşik RAM gerekir.
- Ön planda yakın zamanda kullanılan her destekli EXE için tek bir örnek 30 dakikaya kadar hatırlanır. Sıralama, öğrenilen bekleme süresini aşan hareketsizliği, özel RAM miktarını ve önceki ön plan kullanımını dikkate alır. Yönetici yetkili işlemler, servisler ve alt işlemi olan hedefler atlanır. Değişiklikten önce 15 saniyelik ek hareketsizlik denetimi uygulanır.
- Yerleşik profiller Not Defteri, Paint, Hesap Makinesi, Fotoğraflar, Karakter Eşlem, SumatraPDF, IrfanView, ImageGlass, XnView MP, JPEGView, XPS Viewer, XnView Classic, FastStone Image Viewer, Honeyview ve WinDjView için sürümler dahil 18 tanımı kapsar. Bu adlar yol ve hariç tutma denetimlerini atlayamaz.

### Diğer uygulamaların otomatik keşfi

- Aynı oturumda en fazla sekiz ek işlem adı değerlendirilir. Adaylar C sürücüsünde Program Files veya Program Files (x86) altında, geçerli kullanıcı oturumunda çalışan, normal öncelikli ve küçültülmüş masaüstü uygulamalarıdır. Özel konumlar, uzun veya ASCII dışı göreli yollar, yönetici işlemleri, kritik işlemler ve Windows iş nesneleri kapsam dışıdır. Son kontrolde uygulamanın üst işlemi masaüstü kabuğu olmalı, alt işlemi bulunmamalı ve servis olmadığı doğrulanmalıdır.
- Bilinen tarayıcı, geliştirme, medya, iletişim ve aktarım araçları ile hassas işlere işaret eden adlar ve klasörler elenir. Bunlar sezgisel kontrollerdir. Bir uygulamanın ne yaptığını her durumda belirleyemezler. Kritik bir uygulamayı istisnalara ekleyin.
- Bellek önceliği için aynı işlem ve pencere en az üç dakika boyunca sabit CPU süresi ve G/Ç sayaçları göstermelidir. Her iki müdahale türünde de özel yerleşik bellek tam MiB cinsinden sabit ve en az 32 MiB olmalıdır. 45 saniyeden uzun örnek araları gözlemi sıfırlar.
- CPU için aynı üç dakikalık sürede her aralıkta tek bir mantıksal işlemcinin en fazla %2’si kadar kullanım ve değişmeyen G/Ç sayaçları gerekir. Son 90 saniyede bir miktar işlemci çalışması gözlenmelidir. Tamamen boşta olan işlem CPU müdahalesi almaz. CPU risk puanı 6 veya üzerine ulaşmışsa bu işlem için CPU müdahalesi engellenir.
- Yeni adaylarda müdahale öncesi ve devamındaki zamanlanmış kontrollerde yerel IPv4 ve IPv6 TCP/UDP tablolarının işlem sahipleri incelenir. Dinleyen bir bağlantı noktası dahil eşleşme varsa veya denetim başarısızsa işlem atlanır ya da öncelik geri yüklenir. Geçici tampon 128 KiB ile sınırlıdır. Ağ adresleri kaydedilmez. Yeni bir zamanlayıcı veya hizmet yoktur.

### Arka planda kullanılan uygulamalar

Bir pencerenin açılmaması tek başına uygulamanın gereksiz olduğunu göstermez. Örneğin bir VPN üzerinden dosyalara erişirken VPN penceresini açmayabilirsiniz. Tanınan VPN, mesajlaşma ve tarayıcı uygulamaları otomatik keşifte korunur. Windows servisleri durdurulmaz. Bir tarayıcıyı daha çok kullanmak diğerinin başlangıç kaydını değiştirmez. Desteklenen bir oyun istemcisi başlangıç için öneri alabilir. Değişiklik için onay gerekir.

Ağ kontrolü işlem bazlı ve anlıktır. Başka bir hizmet üzerinden geçen etkinliği ilişkilendiremez ve kontroller arasındaki kısa bağlantıları kaçırabilir. Kritik uygulamalar için **Ayarlar → Hariç tutulan uygulamalar** bölümünü kullanın.

Eğitim başlatmanız gerekmez. Motor, bir uygulamadan ayrıldığınızda başlangıçta iki dakika bekler. İki geri dönüş gözlemledikten sonra son dönüş sürelerinize göre bu süreyi ayarlar. Hızlı geçişlerde tüm adayları daha uzun korur. Bu sırada **Durum** altında **Rapid switching** görünür.

Bellek önceliği düşürüldükten sonraki bir dakika içinde uygulamaya dönerseniz o uygulamaya ek koruma sağlar. Tekrarlanan hızlı dönüşlerde koruma üç kademeye kadar artar. Sonraki bir müdahaleden en az üç dakika sonra dönerseniz bir kademe azalır. Hiç dönmezseniz bunu başarı saymaz. Odak belirsizleştiğinde veya uyku aralığı algılandığında yarım kalan gözlemler iptal edilir. Geri dönüş koruması uygulama geçişlerini kullanır ve bulut modeli gerektirmez.

### EcoQoS ve CPU önceliği

**Otomatik optimizasyon** açıksa motor en az sekiz geçerli yük aralığından sonra, son CPU yükü en az %85 ve öğrenilen ortalamadan en az 10 yüzde puanı yüksekse desteklenen uygulamaları değerlendirir. En az iki geri dönüş gözlemi, düşük hızlı dönüş sıklığı ve ek koruma cezasının olmaması gerekir. Hızlı geçiş sırasında işlem yapılmaz. Etkin veya sıradaki tahmini uygulamaya dokunulmaz.

Pencere 15 saniyelik kontrolde ve sonraki 10 saniyelik müdahalesiz dönemde küçültülmüş kalmalıdır. Yerleşik profiller boşta olmalı, yeni CPU adayları hafif işlem sınırında kalmalı ve G/Ç sayaçları değişmemelidir. Sistem yükü doğrulama sırasında en az %75 olmalıdır. Windows'un yönettiği güç ayarı ve normal CPU önceliği doğrulanırsa [EcoQoS](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setprocessinformation) ve normalin altı CPU önceliği birlikte en fazla yaklaşık 10 saniye uygulanır. CPU ve bellek değişiklikleri aynı anda uygulanmaz. Sınırı aşan etkinlik, odağa dönüş veya yükün %60'ın altına düşmesi erken geri yüklemeyi tetikler. Dışarıdan değiştirilen öncelikler korunur. **Durum → Ayrıntılar** uygulanan EcoQoS sayısını gösterir. İzleyiciyi zorla kapatmak geri yüklemeyi engelleyebilir.

Kullanılabilir RAM %5 eşiğine indiğinde (128–1024 MiB aralığı), keşif, uygulama geçişi veya Windows bellek sinyali bir kontrol başlatabilir. Etkin uygulama ve tahmin edilen sonraki uygulama korunur. Tüm görünür pencereler küçültülmüş olmalı, işlem başlangıç zamanı doğrulanmalı ve bellek müdahalesi için CPU ile G/Ç sayaçları 25 saniye değişmemelidir. Bir defada tek işlemin bellek önceliği normal koşullarda en fazla 10 saniye düşürülür. Yeniden uygulama için iki dakika beklenir. Etkinlik, uygulamaya dönüş, bellek durumunun düzelmesi veya menüyü açma erken geri yüklemeyi tetikler. **Durum → Ayrıntılar** altında kontrol ve uygulama sayıları görünür.

Otomatik optimizasyon, yerleşik istisnalar ve yeni uygulamaların toplu istisnası Windows hesabınızda HKCU\Software\MemoryWatchLite altındaki BackgroundV1 değerinde saklanır. Yeni keşfedilen uygulamaların tekil istisnaları ve canlı işlem eşleşmeleri öğrenmeyi durdurana veya izleyiciyi kapatana kadar bellekte tutulur. 14 günlük toplu sonuçlarda uygulama adı bulunmaz.

Windows hangi sayfaların RAM'den çıkarılacağına karar verir. Yeniden okuma gecikmeye yol açabilir. Zorla kapatma veya geri yükleme hatasında düşük öncelik hedef uygulama kapanana kadar kalabilir. Normal çıkış için **Çıkış** kullanın. Program uygulamaları dondurmaz, çalışma kümelerini boşaltmaz ve güç planını değiştirmez.

## Öğrenme ve gizlilik

**Uygulama geçişlerini öğren** varsayılan olarak açıktır. Kurulu ve taşınabilir sürümler aynı Windows hesabında HKCU\Software\MemoryWatchLite altındaki HabitsV1 değerini paylaşır. Yerel özet dört karşılaştırma kaydını, disk ve dönüş istatistiklerini, en fazla 24 uygulamanın adlarından üretilen sayısal kimlikleri, geçiş ağırlıklarını, geri dönüş koruma düzeylerini, RAM sınıfını ve desteklenen başlangıç uygulamalarının günlük doğrudan kullanım, dolaylı kullanım ve sürekli yük göstergelerini içerir. Kimlikler şifreli değildir. Bilinen uygulama adlarıyla eşleştirilebilir. Bu özet pencere başlığı, tuş içeriği, adres, dosya yolu veya tek tek olayları içermez. İsteğe bağlı başlangıç yedeği ayrı tutulur.

İlk gözlemde, geçişler, disk veya enerji öğrenmesi sürerken yaklaşık beş dakikada bir ve normal çıkışta değişiklikler kaydedilir. Son kayıttan itibaren geçen her tam hafta için geçiş ağırlıkları yükleme sırasında yarıya iner. 30 günlük veya daha eski kayıtlar yüklenmez. Tahminler uygulama bu oturumda tekrar görüldüğünde kullanılabilir. Öğrenmeyi kapatmak geçmişi siler, izlemeyi ve otomatik optimizasyonu siz tekrar açana kadar durdurur. **İzleyicinin bellek önceliğini ayarla** yalnızca izleyicinin kendi bellek önceliğini yönetir. v0.33.0 geçmişi korunur. Enerji profilleri ilk kez v0.34.0 ile kaydedilir. Doğrudan kullanım geçmişi ve uyumlu alışkanlık kayıtları korunur. İlişki çiftleri ve işlem kimlikleri diske yazılmaz.

[Ölçümler](https://github.com/EzerchE/MemoryWatch-Lite/blob/v0.69.0/BENCHMARK.md) · [Geliştirici araçları](https://github.com/EzerchE/MemoryWatch-Lite/blob/v0.69.0/DIAGNOSTICS.tr.md) · [Ticari olmayan kullanım lisansı](https://github.com/EzerchE/MemoryWatch-Lite/blob/v0.69.0/LICENSE) · [Türkçe lisans çevirisi](LICENSE.tr.txt) · [Kahve ısmarla](https://buymeacoffee.com/ezerche)
