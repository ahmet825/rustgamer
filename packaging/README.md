# Paketleme ve yayımlama

Bu klasör, RustGamer CLI'yi winget'e yayımlamak için gereken her şeyi içerir.
Aşağıdaki adımların tamamı **git komutu olmadan**, GitHub web arayüzünden
da yapılabilir.

## 0. Gerçek depo adresini işle

Manifestlerdeki depo adresi `https://github.com/ahmet825/rustgamer` olarak
kuruludur. Farklı bir depoya taşıyacaksanız:

```powershell
.\packaging\set-repo-url.ps1 -RepoUrl "https://github.com/<kullanici>/rustgamer" -UpdateCargoToml
```

Bu komut `PublisherUrl`, `PackageUrl`, `LicenseUrl`, `PublisherSupportUrl` ve
`InstallerUrl` alanlarını günceller; `Cargo.toml` içindeki `repository`
satırını da değiştirir. Betik idempotenttir, tekrar çalıştırmak güvenlidir.

## 1. Release paketini üret

```powershell
.\packaging\build-release.ps1 -Version 0.1.0 -UpdateManifest
```

Betik:

1. `cargo build --release -p rustgamer-cli` ile CLI'yi derler.
2. `dist\rustgamer-cli-x86_64-pc-windows-msvc.zip` üretir (ikili + README).
3. ZIP'in SHA256 özetini hesaplar.
4. `-UpdateManifest` verildiyse manifest dosyalarındaki `InstallerSha256`,
   `InstallerUrl` ve `PackageVersion` alanlarını günceller.

> ZIP her üretimde yeniden oluşur, dolayısıyla SHA256 değişir. Bu yüzden
> **önce** release betiği, **sonra** GitHub'a yükleme yapın; manifest her
> zaman ZIP'in güncel özetini içermelidir.

## 2. GitHub'a release yükle

Adım 2-4 tek komutla da yapılabilir:

```powershell
$env:GH_TOKEN = "<kişisel erişim jetonu>"
.\packaging\publish-github.ps1 -Version 0.1.0
```

Betik: depoyu oluşturur, `v<Version>` etiketli release'i oluşturur, ZIP'i
release'a yükler, winget-pkgs'ı fork'lar, manifest dosyalarını fork'taki dala
yükler ve pull request'i açar. Jeton hiçbir dosyaya yazılmaz.

Elle yapılacaksa:

1. <https://github.com/<kullanici>/rustgamer> deposunu oluşturun (kodu yükleyin:
   `git init`, `git remote add origin ...`, `git push`).
2. Depoda **Releases → New release** bölümüne girin.
3. Etiket: `v0.1.0`, başlık: `RustGamer CLI 0.1.0`.
4. `dist\rustgamer-cli-x86_64-pc-windows-msvc.zip` dosyasını yükleyin.
5. Yayınlayın.

Adres şu biçimde olur (manifestta birebir aynı olmalı):

```
https://github.com/<kullanici>/rustgamer/releases/download/v0.1.0/rustgamer-cli-x86_64-pc-windows-msvc.zip
```

## 3. winget-pkgs deposuna PR

1. <https://github.com/microsoft/winget-pkgs> deposunu **Fork** edin.
2. Fork'u klonlayın:

```powershell
git clone https://github.com/<kullanici>/winget-pkgs.git
```

3. Manifest klasörünü kopyalayın:

```powershell
$src = ".\packaging\winget-pkgs\manifests\m\RustGamer\RustGamer\0.1.0"
$dst = ".\winget-pkgs\manifests\m\RustGamer\RustGamer\0.1.0"
New-Item -ItemType Directory -Force -Path $dst | Out-Null
Copy-Item "$src\*" $dst -Force
```

4. Dal oluşturup gönderin:

```powershell
cd .\winget-pkgs
git switch -c feature/rustgamer-0.1.0
git add manifests/m/RustGamer/RustGamer/0.1.0
git commit -m "New package: RustGamer.RustGamer 0.1.0"
git push origin feature/rustgamer-0.1.0
```

5. Tarayıcıdan fork'unuzdaki dal için **Compare & pull request** açın ve
   `microsoft/winget-pkgs` deposunu hedef seçin.

Microsoft doğrulama ardışık düzeni (manifest şeması, SHA256 eşleşmesi,
URL erişilebilirliği) PR'da otomatik çalışır. Yeşil olduktan sonra paket
birkaç gün içinde winget deposuna alınır.

## 4. Yerelde doğrulama

```powershell
winget validate --manifest .\packaging\winget-pkgs\manifests\m\RustGamer\RustGamer\0.1.0
```

Beklenen çıktı: `Manifest validation succeeded.`

## 5. Kurulumu dene

```powershell
winget install --id RustGamer.RustGamer -e
rustgamer --version
```

> Paket adresi (`RustGamer.RustGamer`) ve `PublisherUrl` değerleri gerçek
> GitHub deposuyla eşleşmelidir; `winget install --id RustGamer.RustGamer -e`
> komutu yalnızca manifest bu depoya yayınlandıktan sonra çalışır.

Arayüzde gösterilen kurulum komutu sunucunun `RUSTGAMER_WINGET_ID` ortam
değişkeniyle belirlenir; varsayılan değer `RustGamer.RustGamer`'dır.
