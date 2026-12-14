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

## 6. Выводы (5 строк prior-art, PSR-срез)

- **Ближайшие аналоги**: OpenCV videostab (two-pass, keypoints+LK, `GaussianMotionFilter` /
  `LpMotionStabilizer`, RANSAC L2/L1) и vid.stab (low-pass или L1-optimal путь Grundmann, optzoom);
  у обоих та же similarity-модель, что у нас; наш конвейер — их класс.
- **Что берём**: (1) L1/Lp-оптимизацию пути (Grundmann CVPR 2011) как опцию к гауссиане — даёт
  static/linear/parabolic сегменты и явный бюджет кропа; (2) робастность трека из L1-статьи (стр. 6:
  сетка 50×50 px, RANSAC в ячейках, L1-фит similarity через LP-солвер при окклюзиях); (3) более
  широкое окно/иной характер сглаживания (ср. vid.stab default smoothing=15 кадров, σ = mu/2;
  OpenCV radius 15, σ = √radius; у нас σ = 12.5 кадров при 50/50 — мерить на равных); (4) метрики
  stability / crop (cropping ratio) / distortion — у нас пока только stability; (5) из L1-статьи
  стр. 4: жёсткие границы правки (zoom 0.9–1.1, поворот ±0.1) как способ не давать кропу/повороту
  уходить; (6) из FCP/Resolve UX — раздельные оси сглаживания и явный пересчёт анализа.
- **Что добавляем**: интеграцию в NLE-конвейер FilmCraft (6K 10-bit 4:2:2, порядок LUT/эффектов,
  GPU-варп PSR, `.stab`, детерминированный анализ, кеш в CLI, экспорт без GPU OOM); проверенный на
  своём материале маппинг Smoothness → σ (у Premiere шкала своя).
- **Чем проверяем**: синтетика с ground truth (ошибка трека, остаточное дрожание), реальный
  DSCF0218 PSR vs Premiere PSR при равных настройках (Denis подтвердил: в обоих PSR), триада
  stability/crop/distortion; для интерьеров — отдельно проверка прямых линий (вертикали/горизонтали
  у краёв не гнутся и не наклоняются сильнее, чем допускает сглаженный поворот).
- **Чем рискуем**: лицензии при заимствовании кода (vid.stab LGPL-2.1+, Gyroflow GPL-3.0);
  вычислительная цена L1-LP на длинных клипах (решается раз в анализ и кешируется); шум метрики на
  сжатом H.264 (измерять по рендеру/PNG, а не по экспорту); ложный вывод «PSR хуже Premiere», пока
  не сверены параметры и сам путь (см. §8).

## 8. Прочитано со страницами и по коду (14.12, PSR-срез)

### Grundmann, Kwatra, Essa. Auto-Directed Video Stabilization with Robust L1 Optimal Camera Paths. CVPR 2011 (8 стр., прочитано)
- **стр. 2**: три класса сегментов пути — постоянный (D P=0, штатив), постоянная скорость (D²P=0,
  панорама/долли), постоянное ускорение (D³P=0, ease-in/out); L1 (а не L2) даёт разреженное
  решение: производные точно ноль на большинстве сегментов, тогда как L2 оставляет малые ненулевые
  градиенты («дрожь в направлении шума»).
- **стр. 3**: модель движения — 2D параметрические преобразования; 4-DOF similarity получается из
  аффинной параметризации условием a=d, b=−c (стр. 3, после ф-лы (6)); путь C_t = F_1…F_t;
  искомое P_t = C_t B_t, B_t — «stabilization/crop transform»; целевая функция
  O(P)=w1|DP|1 + w2|D²P|1 + w3|D³P|1; ограничения — включение углов кроп-окна в кадр (стр. 3–4,
  ф-ла (8)), близость к исходному пути: 0.9≤a_t,d_t≤1.1 (зум), −0.1≤b_t,c_t≤0.1 (поворот/скос),
  |b+c|≤0.05, |a−d|≤0.1 — «не выбрасывать информацию» (стр. 4).
- **стр. 4**: LP через slack-переменные (≈3nN переменных; N — размерность параметризации), веса
  100:1 для аффинной части против трансляционной (разные масштабы); Algorithm 1 — полная постановка.
- **стр. 5**: вариант «feature path» (варп кадра в фиксированное кроп-окно, W_t, B_t=W_t⁻¹) для
  saliency-ограничений (в мягком виде, вес 10).
- **стр. 6**: оценка движения — пирамидальный LK, локальное отсечение выбросов: сетка 50×50 px,
  RANSAC в ячейках (быстрее на ~40%, чем по сегментам), затем фит translation/similarity/affine;
  L2-нормаль нестабильна при окклюзиях → фит в L1 через LP-солвер. Авторы прямо пишут: «similarities
  (like affine transforms) are unable to model non-linear inter-frame motion or rolling shutter
  effects, resulting in noticeable residual wobble» — известное ограничение нашей PSR-модели.
- **стр. 6–7**: «wobble suppression» — разложение P_1⁻¹P_2 = S_2·T_2, замена similarity S_2 на
  гомографию H_2 с сохранением сглаженного остатка T_2, пер-пиксельный варп смешиванием двух
  позиций (средняя ошибка 2–5 px на их данных); это уже выходит за PSR (региональный варп).
- **стр. 8**: скорость ~20 к/с на низком разрешении (wobble suppression медленнее); вывод.

### vid.stab (LGPL-2.1+) — код (`src/transform.c`, `src/l1campathoptimization.c`, `src/localmotion2transform.c`)
- `cameraPathGaussian`: сглаживание абсолютных трансформов ядром радиусом `smoothing` кадров,
  σ² = (smoothing/2)², окно 2·smoothing+1; **дефолт `smoothing=15` кадров** (transform.c:71);
  коррекция = вычесть сглаженное (аддитивно для x, y, alpha, zoom — малые углы).
- `cameraPathOptimalL1`: L1-путь (Grundmann), нужен `relative=1` и бюджет зума; при неудаче
  (клип <4 кадров, нет бюджета зума, LP невыполним) падает обратно на гауссиану.
- `optzoom`: подбирает минимальный постоянный zoom, скрывающий границы (проверка граничных точек
  и углов, бисекция), ограничение ±60%.
- Всё это — двумерная similarity-семейка (x, y, alpha, zoom), как у us; мешей/RS нет.

### OpenCV videostab (opencv_contrib, Apache-2.0) — заголовки и `src/motion_stabilizing.cpp`
- `GaussianMotionFilter`: радиус в кадрах (дефолт 15), вес exp(−i²/σ²), σ по умолчанию √radius;
  усреднение по доступному диапазону.
- `LpMotionStabilizer`: LP (решатель CLP), веса w1=1, w2=10, w3=100, w4=100, trim_ratio=0.1
  (10% кроп по краям), модель ≤ affine (translation/similarity/affine).
- `TwoPassStabilizer` / `OnePassStabilizer`, `KeypointBasedMotionEstimator` (ключевые точки + поток),
  `MotionEstimatorRansacL2/L1`, `wobble_suppression`, `inpainting`, `deblurring` — полный набор
  стадий, но всё на CPU-OpenCV и без NLE-интеграции.

### Что это значит для наших правок (PSR)
1. **Сглаживание**: гауссиана — база; L1-путь (Grundmann) — главный кандидат на опцию/замену,
   особенно для панорам и «дрожащих» проходов (steady-cam look, меньше «плавания» на низких частотах). Нужно
   сравнить с текущей σ-формулой на одинаковой силе сглаживания и с бюджетом кропа.
2. **Трек**: у нас RANSAC по всем фичам и порог 1.0 px на 480–1560 px анализе; в L1-статье —
   локальные RANSAC-ячейки и L1-фит. Проверить на синтетике уровень шума шага и выбросы.
3. **Кроп/зум**: у нас `worst_cover` по всем кадрам (постоянный zoom); в L1-статье включение углов
   кроп-окна — часть LP, поэтому кроп и сглаживание оптимизируются вместе. Сравнить cropping ratio
   с Premiere (Denis: одинаковые настройки PSR) — возможно, часть «мягкости» Premiere — меньше кропа.
4. **Перспектива/субспейс — не внедряем** (решение по интерьерам). В коде/docs это должно быть
   явно: method=2/3 остаются алиасами PSR и это осознанно, а не недоделка (issue #6291 — поправить
   формулировку/ожидания).
5. **Rolling shutter** — отдельным вопросом; в PSR-виде его нет; для интерьерных штативных/плавных
   проходов влияние меньше, чем на экшн-камерах.

## 7. План research (timebox ~1 день)

1. Прочитать 4 статьи (Subspace 2011, L1 2011, Bundled Paths 2013, MeshFlow 2016) и выписать по страницам:
   модель движения, сглаживание, варп, стоимость, ограничения, что переносимо в наш Rust-конвейер.
2. Сверить, как Premiere/Resolve/FCP раскладывают одни и те же параметры (уже видно: у FCP оси раздельные,
   у Resolve — отдельная кнопка анализа и Cropping Ratio, у Premiere — лестница Method + RS Ripple).
3. Решить, что внедряем первым в рамках similarity (L1-сглаживание? робастность трека? framing?), что —
   в регионной модели (mesh/subspace), что — отдельным RS-этапом.
4. Заполнить §6 пятёркой prior-art (после страничных выжимок, не по пересказу) и обновить план этапов.
