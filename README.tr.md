# quietbox-common

[English](README.md) · Türkçe · [Русский](README.ru.md)

quietbox'ın stratejileri üzerinde denediği engelli siteler, [`sites.toml`](sites.toml) dosyasında.
Düzenlenecek tek dosya odur. `src/lib.rs` yalnızca onu
[quietbox-core](https://github.com/quietbox-dpi/quietbox-core)'a verir.

- Yalnızca [EngelliWeb](https://ifade.org.tr/kacgundur/?lang=tr)'in engelli olarak listelediği, iş yerinde de açılabilecek (SFW) siteler.
- Yalnızca çok kişinin ihtiyaç duyduğu siteler: her site kurulumu yavaşlatır.
- Değişiklikler, bir sonraki uygulama sürümüyle mevcut yapılandırması olanlara da ulaşır. Kendi ekledikleri siteler kalır.
- Yeni bir kategorinin uygulamalarda Türkçe ve Rusça adı da olmalıdır.

`cargo test` dosyayı denetler.
