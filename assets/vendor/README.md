# Vendored frontend libraries

These files are checked in so the HTML report and the landing page work offline
and without third-party requests. They are loaded with plain `<script src>` /
`<link>` tags; the standalone report inlines the JS/CSS into a single file.

| File | Package | Version | License | Source |
|---|---|---|---|---|
| `three.min.js` | three | 0.160.0 | MIT | https://cdn.jsdelivr.net/npm/three@0.160.0/build/three.min.js |
| `gsap.min.js` | gsap | 3.12.5 | GreenSock Standard License | https://cdn.jsdelivr.net/npm/gsap@3.12.5/dist/gsap.min.js |
| `ScrollTrigger.min.js` | gsap | 3.12.5 | GreenSock Standard License | https://cdn.jsdelivr.net/npm/gsap@3.12.5/dist/ScrollTrigger.min.js |
| `anime.min.js` | animejs | 3.2.2 | MIT | https://cdn.jsdelivr.net/npm/animejs@3.2.2/lib/anime.min.js |
| `particles.min.js` | particles.js | 2.0.0 | MIT | https://cdn.jsdelivr.net/npm/particles.js@2.0.0/particles.min.js |
| `reveal.js` / `reveal.css` | reveal.js | 4.6.1 | MIT | https://cdn.jsdelivr.net/npm/reveal.js@4.6.1/dist/ |
| `typed.umd.js` | typed.js | 2.1.0 | MIT | https://cdn.jsdelivr.net/npm/typed.js@2.1.0/dist/typed.umd.js |
| `locomotive-scroll.min.js` / `.css` | locomotive-scroll | 4.1.4 | MIT | https://cdn.jsdelivr.net/npm/locomotive-scroll@4.1.4/dist/ |
| `rough.min.js` | roughjs | 4.6.6 | MIT | https://cdn.jsdelivr.net/npm/roughjs@4.6.6/bundled/rough.js |

## Re-downloading

```bash
base=https://cdn.jsdelivr.net/npm
curl -fsSL "$base/three@0.160.0/build/three.min.js" -o three.min.js
curl -fsSL "$base/gsap@3.12.5/dist/gsap.min.js" -o gsap.min.js
curl -fsSL "$base/gsap@3.12.5/dist/ScrollTrigger.min.js" -o ScrollTrigger.min.js
curl -fsSL "$base/animejs@3.2.2/lib/anime.min.js" -o anime.min.js
curl -fsSL "$base/particles.js@2.0.0/particles.min.js" -o particles.min.js
curl -fsSL "$base/reveal.js@4.6.1/dist/reveal.js" -o reveal.js
curl -fsSL "$base/reveal.js@4.6.1/dist/reveal.css" -o reveal.css
curl -fsSL "$base/typed.js@2.1.0/dist/typed.umd.js" -o typed.umd.js
curl -fsSL "$base/locomotive-scroll@4.1.4/dist/locomotive-scroll.min.js" -o locomotive-scroll.min.js
curl -fsSL "$base/locomotive-scroll@4.1.4/dist/locomotive-scroll.min.css" -o locomotive-scroll.min.css
curl -fsSL "$base/roughjs@4.6.6/bundled/rough.js" -o rough.min.js
```

> GSAP is distributed under the GreenSock Standard License (free for most
> uses; see https://gsap.com/standard-license). The other libraries are MIT.
> Keep this file with the vendored code when redistributing.
