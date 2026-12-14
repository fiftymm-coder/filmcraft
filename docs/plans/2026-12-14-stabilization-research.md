# Стабилизация: карта prior art (research note)

Черновик от 14.12.2026. Связанный план и замеры: `2026-12-14-stabilization.md`.
Статус: карта источников собрана по официальным докам, README/заголовкам и аннотациям (ссылки ниже);
страничные выжимки из 4 ключевых статей (Subspace 2011, L1 2011, Bundled Paths 2013, MeshFlow 2016)
— следующий шаг, по правилу prior-art-check в выводы идёт только прочитанное со страницей.

## 1. Наш конвейер сейчас (для сравнения)

`crates/render/src/vfx/temporal.rs` + `track.rs`: анализ в сером на 1/4–1/8 (480/960; в кеше фактически
1560/780) → попарный трек Shi–Tomasi + LK + RANSAC **similarity** (4 DOF) → накопление пути → сглаживание
`tx, ty, rot, log-scale` гауссианой σ = smoothness/100·fps·(0.5+crop_less) → коррекция `S_k ∘ P_k⁻¹`
→ framing (crop / auto-scale с одним zoom на клип / «synth edges» = клэмп) → `affine_warp` на CPU (полный 6K).
`Perspective` и `Subspace Warp` в UI — алиасы similarity (шапка `temporal.rs`, issue #6291). Rolling shutter нет.

## 2. NLE: что в UI и что за этим стоит

### Premiere Pro — Warp Stabilizer
[(Adobe help: Warp Stabilizer settings)](https://helpx.adobe.com/premiere/desktop/add-video-effects/commonly-used-effects/warp-stabilizer-settings.html)
(страница закрыта Akamai для curl/браузера без cookies; текст сверен по поисковой выдаче и пересказам):

- **Result**: Smooth Motion / No Motion.
- **Method** (лестница моделей): Position → Position, Scale, Rotation → Perspective → **Subspace Warp**
  («самая сложная»).
- **Smoothness**, **Preserve Scale**.
- **Framing**: Stabilize Only / Crop / Auto-scale / Synthesize Edges; **Max Scale**, **Action-safe Margin**,
  **Additional Scale**.
- **Detailed Analysis**; **Rolling Shutter Ripple**: Automatic / Enhanced Reduction.

Research-след Adobe:
- **Liu, Gleicher, Wang, Jin, Agarwala. Subspace Video Stabilization. ACM TOG 30(1), 2011**
  (Portland State / U. Wisconsin / **Adobe Systems**);
  [project page](http://web.cecs.pdx.edu/~fliu/project/subspace_stabilization/):
  треки собираются в матрицу траекторий → низкоранговое разложение → сглаживание/фиттинг в подпространстве
  низкой размерности → moving factorization для длинных видео; работает на параллаксе; демо со снятием
  rolling shutter. Название «Subspace Warp» и авторство Adobe — почти наверняка источник этого метода.
- **Grundmann, Kwatra, Castro, Essa. Calibration-Free Rolling Shutter Removal** (Google, ~2012)
  [PDF](https://static.googleusercontent.com/media/research.google.com/en//pubs/archive/37744.pdf):
  модельный wobble без калибровки камеры — вероятная основа Rolling Shutter Ripple.
- **Grundmann, Kwatra, Essa. Auto-Directed Video Stabilization with Robust L1 Optimal Camera Paths. CVPR 2011**
  [PDF](https://static.googleusercontent.com/media/research.google.com/en//pubs/archive/37041.pdf):
  путь из static/linear/parabolic сегментов, решается как L1-задача с бюджетом кропа.

### DaVinci Resolve
- На Edit/Color page: **Stabilization**: модели **Translation / Similarity / Perspective** (в старых/студийных
  режимах также Transformation), **Camera Lock**, **Zoom** (кроп-компенсация), **Cropping Ratio**; после смены
  режима надо нажать Stabilize заново; для Fusion — отдельный tracker/planar-подход.
  Источники: [Blackmagic forum, «Stabilization modes»](https://forum.blackmagicdesign.com/viewtopic.php?f=21&t=104339)
  (со ссылкой на Reference Manual p. 756), [davinciresolveclub, Stabilize Video in DaVinci Resolve](https://davinciresolveclub.com/davinci-resolve-stabilize-video/).
- Смысл для нас: та же лестница моделей, что у Premiere, но без subspасе-варпа; «Stabilize» — явная кнопка
  анализа (у нас её нет, есть в карточке t_e2e66cb8).

### Final Cut Pro
- [Apple Support: Correct shaky video in FCP](https://support.apple.com/guide/final-cut-pro/correct-shaky-video-verbacf92b/mac):
  Stabilization: **Automatic** → выбирает между **SmoothCam** (слайдеры Translation/Rotation/Scale Smooth)
  и **InertiaCam** (для панорам/зумов; при анализе может появиться **Tripod Mode**); отдельный чекбокс
  **Rolling Shutter**. То есть та же триада «модель + сглаживание + RS», параметры разложены по осям.

## 3. Открытый код

| Проект | Лицензия | Модель движения | Сглаживание | Варп / края | Чего нет | Что нам полезно |
|---|---|---|---|---|---|---|
| **vid.stab** (libvidstab, ffmpeg filter) — [GitHub](https://github.com/georgmartius/vid.stab), [features](https://public.hronopik.de/vid.stab/features.php?lang=en) | LGPL-2.1-or-later | measurement fields (translation, rotation) | low-pass **или L1-optimal** (Grundmann) через встроенный LP-солвер | zoom/optzoom, заливка blank/prev frame, интерполяция | mesh/параллакс, RS | концепция L1-пути и optzoom; эталон для проверки |
| **OpenCV videostab** (opencv_contrib) — заголовки `modules/videostab/include/opencv2/videostab/*.hpp` | Apache-2.0 | keypoints+optical flow (`KeypointBasedMotionEstimator`), модели translation/similarity/affine/homography, RANSAC L1/L2 | `GaussianMotionFilter`, `LpMotionStabilizer` | `inpainting.hpp`, `wobble_suppression.hpp`, `deblurring.hpp`; TwoPass/OnePassStabilizer | регионы/subspace | ближайшая к нашей архитектуре реализация (two-pass оффлайн); их набор фильтров и wobble suppression |
| **Gyroflow** (Gyroflow Core, Rust) — [GitHub](https://github.com/gyroflow/gyroflow), [docs: stabilization](https://docs.gyroflow.xyz/app/advanced-usage/stabilization) | GPL-3.0 | **гироскоп/IMU**, не изображение; лins-дисторсия, RS-коррекция | «Default» (адаптивное по скорости время), «Plain 3D» (Smoothness в секундах), «Fixed camera»; horizon lock; adaptive/static zoom | GPU (wgpu), zero-copy, ядро без ffmpeg/OpenCV, плагины Premiere/Resolve/FCP | — (нужен gyro в файле) | архитектурный образец Rust+GPU-конвейера и UX (horizon lock, adaptive zoom); код — только с оглядкой на GPL-3.0 |
| Исследовательский код (unofficial): L1Stabilizer, MeshFlow, BundledCameraPath, content-preserving warps | разное | — | — | — | production-качество | псевдокод/математика для порта в Rust |

Ключевое: **ни один открытый проект не даёт всего, что обещает Premiere** (subspace/mesh + RS
ripple + synth edges). Наша similarity-ветка — не тупик, а нижняя ступень той же лестницы.

## 4. Публикации (классика и что из неё берётся)

Таксономия (три стадии: motion estimation → motion smoothing/compensation → warping/synthesis):
- Wang et al. **Video stabilization: A comprehensive survey**. Neurocomputing, 2023 (doi 10.1016/j.neucom.2022.10.008).
- **Video Stabilization: A Comprehensive Survey from Classical Mechanics to Deep Learning Paradigms**. MDPI 2025 (https://www.mdpi.com/2673-3951/6/2/49).

Классика:
- Matsushita et al. **Full-Frame Video Stabilization with Motion Inpainting**. TPAMI 2006 — ветка «полный кадр»
  (синтез/инпейнтинг краёв).
- Gleicher & Liu. **Re-cinematography**. ACM TOMCCAP 2008 — плавность против намеренного движения.
- Liu et al. **Content-Preserving Warps for 3D Video Stabilization**. SIGGRAPH 2009 — mesh-варп (сетка гомографий).
- Grundmann et al. **L1 Optimal Camera Paths**. CVPR 2011 — L1-путь (static/linear/parabolic), бюджет кропа;
  используется в vid.stab и OpenCV (`LpMotionStabilizer`).
- Liu et al. **Subspace Video Stabilization**. ACM TOG 2011 (Adobe) — подпространство траекторий; вероятный
  первоисточник Premiere «Subspace Warp».
- Grundmann et al. **Calibration-Free Rolling Shutter Removal** (2012) — RS-wobble без калибровки.
- Liu et al. **Bundled Camera Paths**. SIGGRAPH 2013 — связка локальных L1-путей + content-preserving warp (mesh).
- Bell et al. **A Non-Linear Filter for Gyroscope-Based Video Stabilization**. ECCV 2014 (NVIDIA) — гироскоп + RS.
- Liu et al. **MeshFlow: Minimum Latency Online Video Stabilization**. ECCV 2016 — сеточное поле движения,
  онлайн/низкая задержка; кандидат на дешёвую регионную модель.
- Deep learning: DIFRINT (TOG 2020), DUT (2020), FuSta (ICCV 2021), NLAF/NNDVS (ICCV 2023), Oryx/Fast-Stab (ICCV 2023)
  — full-frame синтез (без кропа), оффлайн и тяжёлый GPU; для 6K 10-bit 4:2:2 NLE-таймлайна сейчас не путь
  (тайминг, разрешение, цвет, временная консистентность), но идеи синтеза краёв стоит держать в виду.

Метрики: у Grundmann et al. качество — триада **stability / cropping ratio / distortion**. У нас в §7.3
сейчас только stability (HF-дрожание); crop (сколько FOV съел zoom) и distortion (параллакс/локальный варп)
надо добавить в стенд.

## 5. Устройства (in-camera EIS)

- **GoPro HyperSmooth**: «identifies the camera's motion and crops the image sensor a small amount to reduce
  the shake» ([GoPro community: What is HyperSmooth](https://community.gopro.com/s/article/What-is-HyperSmooth?language=en_US));
  Horizon Lock (до 360°), HyperSmooth 5.0+; GoPro HERO5+ пишет gyro-данные (поддерживаются Gyroflow).
- **DJI Osmo Action**: RockSteady 3.0 / RockSteady 3.0+ (сильнее кроп) / HorizonSteady;
  DJI: «EIS tracks the camera's motion with a gyroscope. For each frame, the camera works out how far it moved
  and shifts or rotates…» ([DJI: Action camera stabilization explained](https://store.dji.com/uk/content/action-camera-stabilization));
  HorizonSteady ограничен разрешением/частотой в некоторых режимах (specs).
- **iPhone Action mode**: сильная стабилизация при тряске/вибрациях (Apple Newsroom, iPhone 14), «works best in
  bright light» (Apple Support); деталей алгоритма Apple не публикует; публично — сильнее кроп + сенсоры.
- **Общий принцип устройств**: причинная (real-time) EIS по гиро/IMU + кроп сенсора (+ OIS-объектив в гибриде),
  кадры из будущего недоступны; нужна калибровка/синхронизация сенсоров и учёт rolling shutter.
- **Для FilmCraft**: Fujifilm X-T5 не пишет gyro — для наших файлов доступен только content-based оффлайн-подход
  (как Premiere/Resolve/FCP). Гиро-ветка — отдельная будущая фича для камер с gyro (GoPro/Sony/DJI; ядро Gyroflow).

## 6. Выводы (5 строк prior-art)

- **Ближайшие аналоги**: OpenCV videostab (two-pass, keypoints+LK, Gaussian/Lp, similarity/homography) — наша же
  архитектура; vid.stab (L1-путь, optzoom); для регионов — Subspace Video Stabilization (Adobe, 2011),
  Bundled Paths (2013), MeshFlow (2016).
- **Что берём**: (1) L1/Lp-сглаживание пути как альтернативу гауссиане (контроль «штатив/панорама», бюджет кропа);
  (2) mesh/subspace-модель для регионов и параллакса (сетка коррекций на кадр); (3) модель rolling shutter
  (Grundmann 2012) отдельным шагом; (4) метрики stability/crop/distortion в стенд; (5) инженерные приёмы Gyroflow
  (Rust/GPU zero-copy, adaptive zoom, horizon lock) — идеи, не код (GPL-3.0).
- **Что добавляем**: интеграцию в NLE-конвейер FilmCraft (6K 10-bit 4:2:2, порядок LUT/эффектов, GPU-эффекты,
  `.stab` v3 с сеткой, детерминированный анализ, кеш в CLI, экспорт без GPU OOM) — этого нет ни у кого из OSS.
- **Чем проверяем**: синтетика с ground truth, реальный DSCF0218 (PSR vs Premiere PSR), триада
  stability/crop/distortion, страничные выжимки статей.
- **Чем рискуем**: объём mesh-варпа и формата пути; лицензии (Gyroflow GPL-3.0, vid.stab LGPL-2.1+);
  время анализа/память на 6K; соблазн уйти в deep-learning синтез до того, как закрыт классический базис.

## 7. План research (timebox ~1 день)

1. Прочитать 4 статьи (Subspace 2011, L1 2011, Bundled Paths 2013, MeshFlow 2016) и выписать по страницам:
   модель движения, сглаживание, варп, стоимость, ограничения, что переносимо в наш Rust-конвейер.
2. Сверить, как Premiere/Resolve/FCP раскладывают одни и те же параметры (уже видно: у FCP оси раздельные,
   у Resolve — отдельная кнопка анализа и Cropping Ratio, у Premiere — лестница Method + RS Ripple).
3. Решить, что внедряем первым в рамках similarity (L1-сглаживание? робастность трека? framing?), что —
   в регионной модели (mesh/subspace), что — отдельным RS-этапом.
4. Заполнить §6 пятёркой prior-art (после страничных выжимок, не по пересказу) и обновить план этапов.
