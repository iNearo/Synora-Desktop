<p align="center"><img src="assets/banner.svg" alt="Synora — replay coaching for osu!lazer standard"></p>

<p align="center"><a href="https://github.com/iNearo/Synora-Desktop/releases/latest/download/Synora.exe"><b>Download Synora.exe</b></a> · <a href="https://github.com/iNearo/Synora-Desktop/releases/latest/download/Synora.zip">ZIP</a> · <a href="#english">English</a> · <a href="#credits">Credits</a> · <a href="LICENSE">License</a></p>

<div dir="rtl">

## مدربك الشخصي في osu!lazer

يحلل Synora لعبك تلقائيًا بعد كل ماب، ويوضح وين ضاعت الميسات ووش تحتاج تتدرب عليه. التحليل محلي على جهازك، بدون اشتراك أو حساب أو AI يحتاج تحميل.

| | |
|---|---|
| 🎯 **إعادة الميسات** | تصوير بطيء لحركة المؤشر والضغطات قبل الميس وبعده |
| 🔥 **خريطة التصويب** | الاتجاهات والمسافات اللي تتكرر فيها أخطاؤك |
| 🕸️ **رادار المهارات** | تقدير ثماني مهارات ومقارنتها بلعبك السابق |
| 📈 **التطور** | إحصائيات يومية وأسبوعية وشهرية ومقارنة الجلسات |
| 🗺️ **التدريب** | مابات من مكتبتك، ومابات Ranked جديدة بمستواك مع **تحميل مباشر** ينضاف لـ osu! بعد ما تخلص لعبتك |
| 🌐 **عربي وإنجليزي** | إعداد سريع لأول تشغيل واكتشاف مجلد اللعبة |

### التشغيل
1. حمّل `Synora.exe` (أو `Synora.zip` إذا تبي الملفات معه).
2. شغّله واختر اللغة وجهاز اللعب وهدفك.
3. انتظر فهرسة المابات أول مرة، ثم خلّ البرنامج مفتوح والعب ماب كاملة في osu!lazer standard.

> يقرأ Synora سجلات اللعبة وملفات الريبلاي والمابات فقط، ولا يقرأ ذاكرة اللعبة. أسباب الميسات ودرجات المهارات تقديرية. البرنامج غير موقّع، لذلك قد يطلب ويندوز تأكيد التشغيل. الحقوق والتراخيص كاملة داخل البرنامج من الإعدادات.

</div>

## Screenshots

<p><img src="assets/screenshot-dashboard.png" width="49%" alt="Dashboard"> <img src="assets/screenshot-review.png" width="49%" alt="Miss replay"></p>
<p><img src="assets/screenshot-progress.png" width="49%" alt="Skill radar and progress"></p>

<a id="english"></a>
## English

Synora is a local replay coach for osu!lazer standard on Windows. After each completed play it explains misses, timing, cursor movement and recurring patterns. It includes slow-motion miss replay, an aim heatmap, an eight-axis skill estimate, progress statistics and practice suggestions from your installed maps, plus new ranked maps at your level with one-click download that imports into osu!lazer after your current play. There are no accounts, subscriptions or model downloads.

**Requirements:** Windows 10/11 x64, Microsoft Edge WebView2 Runtime and osu!lazer. Synora is unsigned, so Windows SmartScreen may ask you to confirm. Startup with osu! and automatic updates are optional and off by default.

**Privacy:** Synora reads game logs, replay and beatmap files locally. It does not inspect game memory. Beatmap artwork is loaded from `assets.ppy.sh`. The Practice maps tab sends only a star range and the played map hash to the public mirror `catboy.best` (fallback `osu.direct`), and downloads a map only when you press its button. Optional update checks contact GitHub.

### Build

```powershell
cargo build --locked --release --bin live_osu_coach
```

<a id="credits"></a>
## Rights & credits

**© 2026 [iNearo](https://github.com/iNearo).** Contributors retain rights to their original contributions. Synora may be used, studied, modified and shared for free with credit preserved. Selling it, charging for access or removing attribution is not allowed. See [LICENSE](LICENSE). The full license and notices are also built into the app under Settings → Rights & licenses. Third-party components keep their own licenses. See [CREDITS](CREDITS.md) and [notices](THIRD-PARTY-NOTICES.txt).

Synora is an independent community project, not affiliated with or endorsed by ppy or osu!. osu!, songs, beatmaps and artwork belong to their respective owners.