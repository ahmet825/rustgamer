//! Kurulum komutları ve winget bağlantıları.
//!
//! Arayüzde gösterilen tüm winget komutları burada üretilir. Paket kimlikleri
//! ortam değişkenlerinden gelir (`RUSTGAMER_WINGET_ID` vb.), böylece tek bir
//! yerde değiştirilince hem CLI hem arayüz aynı kimliği kullanır.

use crate::config::Config;
use crate::render::esc;

/// winget kurulum komutu (kesin kimlikle).
pub fn winget_command(package_id: &str) -> String {
    format!("winget install --id {package_id} -e")
}

/// winget paket sayfası bağlantısı.
pub fn package_url(package_id: &str) -> String {
    format!("https://winget.run/{package_id}")
}

/// Kopyalanabilir kurulum bloğu.
fn install_block(title: &str, description: &str, package_id: &str, note: &str) -> String {
    let command = winget_command(package_id);
    format!(
        "<div class=\"install\">\
         <div class=\"install-head\"><h3>{title}</h3><span class=\"tag lang\">{package}</span></div>\
         <p class=\"muted\">{description}</p>\
         <div class=\"install-cmd\">\
         <code>{command}</code>\
         <button class=\"btn small copy\" type=\"button\" data-copy=\"{command_attr}\">\
         Kopyala</button>\
         <a class=\"btn small ghost\" href=\"{url}\" target=\"_blank\" rel=\"noopener\">\
         winget sayfas&#305;</a>\
         </div>{note}</div>",
        title = esc(title),
        package = esc(package_id),
        description = esc(description),
        command = esc(&command),
        command_attr = esc(&command),
        url = esc(&package_url(package_id)),
        note = note,
    )
}

/// RustGamer CLI kurulum bloğu (öğrencinin ihtiyaç duyduğu asıl araç).
pub fn cli_block(config: &Config) -> String {
    install_block(
        "RustGamer CLI",
        "Challenge kodunu indiren, ilerlemeyi bildiren ve çözümü gönderen komut satırı aracı.",
        &config.winget_package_id,
        "",
    )
}

/// Sunucunun ihtiyaç duyduğu araçların kurulum bloğu.
pub fn tools_block(config: &Config) -> String {
    let mut out = String::new();
    out.push_str(&install_block(
        "Rust (rustup)",
        "Challenge projesi Rust ile yazılıyor; `cargo test` için toolchain gerekli.",
        &config.rust_package_id,
        "",
    ));
    out.push_str(&install_block(
        "Git",
        "Starter kodu klonlamak ve çözümü göndermek için gerekir.",
        &config.git_package_id,
        "",
    ));
    out.push_str(&install_block(
        "GitHub CLI (gh)",
        "Sunucu gerçek GitHub reposu kuracaksa gerekir; yerel sağlayıcıda gerekmez.",
        &config.gh_package_id,
        "",
    ));
    out
}

/// Ana sayfa / panel için kısa kurulum özeti.
pub fn summary_panel(config: &Config) -> String {
    format!(
        "<div class=\"panel install-panel\">\
         <h2>CLI kurulumu</h2>\
         <p class=\"muted\">Komut satırı aracını winget ile kur, sonra \
         <code>rustgamer login</code> ile giriş yap.</p>\
         {block}\
         <p class=\"muted small\">Ayr&#305;nt&#305;l&#305; kurulum (Rust, Git, gh) \
         <a href=\"/install\">Kurulum sayfas&#305;</a>.</p>\
         </div>",
        block = cli_block(config)
    )
}

/// Kurulum sayfas&#305;n&#305;n gövdesi.
pub fn page_body(config: &Config) -> String {
    format!(
        "<section>\
         <div class=\"page-head\">\
         <h1>Kurulum</h1>\
         <p class=\"lede\">Windows&#8217;ta winget ile kurulum yap&#305;l&#305;r. \
         Her komut tek t&#305;kla kopyalan&#305;p &#231;al&#305;&#351;t&#305;r.</p>\
         </div>\
         <div class=\"panel\">\
         <h2>RustGamer CLI</h2>\
         <p class=\"muted\">Platformun komut sat&#305;r&#305; arac&#305;. Bu arac&#305; \
         olmadan <code>download</code>, <code>ping</code> ve <code>submit</code> \
         komutlar&#305; &#231;al&#305;&#351;maz.</p>\
         {cli}\
         </div>\
         <div class=\"panel\">\
         <h2>Challenge i&ccedil;in ihtiya&#231; duydu&#311;u ara&ccedil;lar</h2>\
         {tools}\
         </div>\
         <div class=\"panel\">\
         <h2>Kurulumdan sonra</h2>\
         <ol class=\"chapters-flow\">\
         <li><code>rustgamer login --email sen@ornek.com</code></li>\
         <li><code>rustgamer download</code></li>\
         <li><code>rustgamer doctor</code> &mdash; ortam&#305; kontrol eder</li>\
         <li><code>cd pacman-challenge-...</code> ve <code>cargo test</code></li>\
         <li><code>rustgamer submit</code></li>\
         </ol>\
         <p class=\"muted\">Platform adresi farkl&#305;ysa \
         <code>rustgamer --server https://... status</code> kullan.</p>\
         </div>\
         </section>",
        cli = cli_block(config),
        tools = tools_block(config),
    )
}
