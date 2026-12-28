# Engines and sources

<!-- Written by tests/engine_docs.rs from data/engines. Do not edit. -->

Every figure in tenka, with its market, model year and sources. A figure is
confirmed by the manufacturer or by two independent sources that agree.
Anything else is shown as "not confirmed".

## Reading the figures

**Why so many engines make 280 PS.** From 1989 to 2004, Japanese makers agreed
not to go over 280 PS for cars sold at home. The figures here are the official
ones, so an engine may have made more. tenka marks them with an asterisk. Honda
ended it with the 300 PS Legend.
Sources: [Best Car](https://bestcarweb.jp/feature/column/726988),
[Kuruma News](https://kuruma-news.jp/post/116022),
[Car Throttle](https://www.carthrottle.com/features/japanese-gentlemans-agreement-explained),
[Honda, 2004 Legend](https://global.honda/jp/news/2004/4041007-legend.html) (manufacturer).

**How big a rotary is.** tenka uses the maker's size, which counts one chamber
per rotor: 1.3 L for the 13B-REW and 2.0 L for the 20B-REW. A rotor fires on
every turn of the shaft and a piston on every second turn, so some people double
the size to compare them. That also halves the power per litre.
Sources: [Jalopnik](https://jalopnik.com/2070903/rotary-displacement-vs-piston-engine-math/),
[Wikipedia](https://en.wikipedia.org/wiki/Mazda_Wankel_engine).

## All engines

| Engine | Car | Power | Torque | Displacement | Bore × stroke | Firing order | Redline |
|---|---|---|---|---|---|---|---|
| [1LR-GUE](#1lr-gue) | Lexus LFA | 560 PS @ 8700 | 480 N·m @ 7000 | 4805 cc V10 | 88.0 × 79.0 mm | not confirmed | 9000 rpm |
| [F20C](#f20c) | Honda S2000 (AP1) | 250 PS @ 8300 | 218 N·m @ 7500 | 1997 cc inline-4 | 87.0 × 84.0 mm | 1-3-4-2 | 9000 rpm |
| [B16B](#b16b) | Honda Civic Type R (EK9) | 185 PS @ 8200 | 160 N·m @ 7500 | 1595 cc inline-4 | 81.0 × 77.4 mm | 1-3-4-2 | 8400 rpm |
| [B18C](#b18c) | Honda Integra Type R (DC2) | 200 PS @ 8000 | 181 N·m @ 7500 | 1797 cc inline-4 | 81.0 × 87.2 mm | 1-3-4-2 | 8400 rpm |
| [K20A](#k20a) | Honda Integra Type R (DC5) | 220 PS @ 8000 | 206 N·m @ 7000 | 1998 cc inline-4 | 86.0 × 86.0 mm | 1-3-4-2 | 8400 rpm |
| [13B-REW](#13b-rew) | Mazda RX-7 Type RS (FD3S) | 280 PS @ 6500 | 314 N·m @ 5000 | 1308 cc 2-rotor | rotary | 1-2 | 8000 rpm |
| [C30A](#c30a) | Honda NSX (NA1) | 280 PS @ 7300 | 294 N·m @ 5400 | 2977 cc V6 | 90.0 × 78.0 mm | 1-4-2-5-3-6 | 8000 rpm |
| [EJ207](#ej207) | Subaru Impreza WRX STI (GDB) | 280 PS @ 6400 | 422 N·m @ 4400 | 1994 cc flat-4 | 92.0 × 75.0 mm | 1-3-2-4 | 8000 rpm |
| [RB26DETT](#rb26dett) | Nissan Skyline GT-R (BNR34) | 280 PS @ 6800 | 392 N·m @ 4400 | 2568 cc inline-6 | 86.0 × 73.7 mm | 1-5-3-6-2-4 | 8000 rpm |
| [4A-GE](#4a-ge) | Toyota Sprinter Trueno (AE86) | 130 PS @ 6600 | 149 N·m @ 5200 | 1587 cc inline-4 | 81.0 × 77.0 mm | 1-3-4-2 | 7600 rpm |
| [1JZ-GTE](#1jz-gte) | Toyota Chaser Tourer V (JZX100) | 280 PS @ 6200 | 378 N·m @ 2400 | 2491 cc inline-6 | 86.0 × 71.5 mm | 1-5-3-6-2-4 | 7000 rpm |
| [20B-REW](#20b-rew) | Mazda Eunos Cosmo Type S | 280 PS @ 6500 | 402 N·m @ 3000 | 1962 cc 3-rotor | rotary | 1-2-3 | 7000 rpm |
| [3M](#3m) | Toyota 2000GT (MF10) | 150 PS @ 6600 | 175 N·m @ 5000 | 1988 cc inline-6 | 75.0 × 75.0 mm | not confirmed | 7000 rpm |
| [4B11T](#4b11t) | Mitsubishi Lancer Evolution X GSR | 280 PS @ 6500 | 422 N·m @ 3500 | 1998 cc inline-4 | 86.0 × 86.0 mm | 1-3-4-2 | 7000 rpm |
| [4G63T](#4g63t) | Mitsubishi Lancer Evolution IX GSR | 280 PS @ 6500 | 400 N·m @ 3000 | 1997 cc inline-4 | 85.0 × 88.0 mm | 1-3-4-2 | 7000 rpm |
| [6G72](#6g72) | Mitsubishi GTO Twin Turbo | 280 PS @ 6000 | 427 N·m @ 2500 | 2972 cc V6 | 91.1 × 76.0 mm | 1-2-3-4-5-6 | 7000 rpm |
| [RB25DET](#rb25det) | Nissan Skyline 25GT Turbo (ER34) | 280 PS @ 6400 | 343 N·m @ 3200 | 2498 cc inline-6 | 86.0 × 71.7 mm | 1-5-3-6-2-4 | 7000 rpm |
| [VG30DETT](#vg30dett) | Nissan Fairlady Z 300ZX (Z32) | 280 PS @ 6400 | 388 N·m @ 3600 | 2960 cc V6 | 87.0 × 83.0 mm | 1-2-3-4-5-6 | 7000 rpm |
| [VR38DETT](#vr38dett) | Nissan GT-R (R35) | 480 PS @ 6400 | 588 N·m @ 3200 | 3799 cc V6 | 95.5 × 88.4 mm | 1-2-3-4-5-6 | 7000 rpm |
| [2JZ-GTE](#2jz-gte) | Toyota Supra RZ (JZA80) | 280 PS @ 5600 | 451 N·m @ 3600 | 2997 cc inline-6 | 86.0 × 86.0 mm | 1-5-3-6-2-4 | 6800 rpm |
| [EG33](#eg33) | Subaru Alcyone SVX | 240 PS @ 6000 | 309 N·m @ 4800 | 3318 cc flat-6 | 96.9 × 75.0 mm | 1-6-3-2-5-4 | 6500 rpm |
| [3S-GTE](#3s-gte) | Toyota Celica GT-Four (ST205) | 255 PS @ 6000 | 304 N·m @ 4000 | 1998 cc inline-4 | 86.0 × 86.0 mm | 1-3-4-2 | not confirmed |
| [E07A](#e07a) | Honda Beat (PP1) | 64 PS @ 8100 | 60 N·m @ 7000 | 656 cc inline-3 | 66.0 × 64.0 mm | not confirmed | not confirmed |
| [S20](#s20) | Nissan Skyline 2000GT-R (KPGC10) | 160 PS @ 7000 | 177 N·m @ 5600 | 1989 cc inline-6 | 82.0 × 62.8 mm | not confirmed | not confirmed |
| [SR20DET](#sr20det) | Nissan Silvia Spec-R (S15) | 250 PS @ 6400 | 275 N·m @ 4800 | 1998 cc inline-4 | 86.0 × 86.0 mm | 1-3-4-2 | not confirmed |

## 1LR-GUE

Lexus LFA

- **Power:** 560 PS @ 8700 rpm (Japan, 2010) [Toyota catalogue (toyota.jp)](https://toyota.jp/ucar/catalog/brand-LEXUS/car-LFA/201012/10071060/) (manufacturer).
- **Torque:** 480.0 N·m @ 7000 rpm (Japan, 2010) [Toyota catalogue (toyota.jp)](https://toyota.jp/ucar/catalog/brand-LEXUS/car-LFA/201012/10071060/) (manufacturer). Conflict: Wikipedia puts the torque peak at 6,800 rpm.
- **Displacement:** 4805 cc (Japan, 2010) [Toyota catalogue (toyota.jp)](https://toyota.jp/ucar/catalog/brand-LEXUS/car-LFA/201012/10071060/) (manufacturer).
- **Bore × stroke:** 88.0 × 79.0 mm (Japan, 2010) [Toyota catalogue (toyota.jp)](https://toyota.jp/ucar/catalog/brand-LEXUS/car-LFA/201012/10071060/) (manufacturer).
- **Redline:** 9000 rpm (All, 2010) [Wikipedia, Lexus LFA](https://en.wikipedia.org/wiki/Lexus_LFA), [Drifted, 1LR-GUE](https://www.drifted.com/1lr-gue/). The fuel cut is at 9,500 rpm.
- **Not confirmed: firing order.** The two descriptions found do not agree: a YouTube title and a note on the order of the banks.
- **Fact:** Revs from idle to redline in 0.6 s, so it needed a digital tachometer. [Wikipedia, Lexus LFA](https://en.wikipedia.org/wiki/Lexus_LFA), [Drifted, 1LR-GUE](https://www.drifted.com/1lr-gue/).

## F20C

Honda S2000 (AP1)

- **Power:** 250 PS @ 8300 rpm (Japan, 1999) [Honda VTEC history, F20C](https://www.honda.co.jp/sportscar/vtec_history/F20C/) (manufacturer).
- **Torque:** 217.7 N·m @ 7500 rpm (Japan, 1999) [Honda VTEC history, F20C](https://www.honda.co.jp/sportscar/vtec_history/F20C/) (manufacturer). Honda gives 22.2 kgm, converted here.
- **Displacement:** 1997 cc (Japan, 1999) [Honda VTEC history, F20C](https://www.honda.co.jp/sportscar/vtec_history/F20C/) (manufacturer).
- **Bore × stroke:** 87.0 × 84.0 mm (Japan, 1999) [Honda VTEC history, F20C](https://www.honda.co.jp/sportscar/vtec_history/F20C/) (manufacturer).
- **Firing order:** 1-3-4-2 (All, 1999) [Haltech, F20C (AP1) engine](https://support.haltech.com/portal/en/kb/articles/f20c-ap1-engine), [Motor Car History, Honda F20C](https://motor-car.net/honda-engines/item/26515-honda-f20c-engine).
- **Redline:** 9000 rpm (Japan, 1999) [Honda engine technology, F20C](https://global.honda/jp/tech/engine/car/F20C_S2000_vtec/) (manufacturer), [supercars.net, 2000 Honda S2000](https://www.supercars.net/blog/2000-honda-s2000-2/). Honda's maximum allowed engine speed. Conflict: Wikipedia gives 8,800 and 8,900 rpm.
- **Fact:** Its pistons average 25.2 m/s at 9,000 rpm, faster than F1 at the time. [Honda engine technology, F20C](https://global.honda/jp/tech/engine/car/F20C_S2000_vtec/) (manufacturer).

## B16B

Honda Civic Type R (EK9)

- **Power:** 185 PS @ 8200 rpm (Japan, 1997) [Honda Civic Type R fact book](https://www.honda.co.jp/factbook/auto/CIVIC/19970822/cv97-013.html) (manufacturer).
- **Torque:** 159.8 N·m @ 7500 rpm (Japan, 1997) [Honda Civic Type R fact book](https://www.honda.co.jp/factbook/auto/CIVIC/19970822/cv97-013.html) (manufacturer). Honda gives 16.3 kgm, converted here.
- **Displacement:** 1595 cc (Japan, 1997) [Honda Civic Type R fact book](https://www.honda.co.jp/factbook/auto/CIVIC/19970822/cv97-013.html) (manufacturer).
- **Bore × stroke:** 81.0 × 77.4 mm (Japan, 1997) [Honda Civic Type R fact book](https://www.honda.co.jp/factbook/auto/CIVIC/19970822/cv97-013.html) (manufacturer).
- **Firing order:** 1-3-4-2 (All, 1997) [Haltech, Honda B series engine](https://support.haltech.com/portal/en/kb/articles/b-series), [REREV, Honda 1.6L firing order](https://rerev.com/firing-orders/honda/1-6l/), [Cars Counsel, B series firing order](https://carscounsel.com/b-series-firing-order/).
- **Redline:** 8400 rpm (Japan, 1997) [Jalopnik, highest-revving four-cylinders](https://jalopnik.com/2348520/highest-revving-4-cylinder-engines-production-cars), [Wikipedia, Honda B engine](https://en.wikipedia.org/wiki/Honda_B_engine). Conflict: Autocar NZ writes of a 9,000 rpm redline, but describes red markings from 8,400.
- **Fact:** Makes 116 PS per litre without a turbo, going by Honda's own figures. [Honda Civic Type R fact book](https://www.honda.co.jp/factbook/auto/CIVIC/19970822/cv97-013.html) (manufacturer).

## B18C

Honda Integra Type R (DC2)

- **Power:** 200 PS @ 8000 rpm (Japan, 1995) [Honda VTEC history, B18C](https://www.honda.co.jp/sportscar/vtec_history/B18C/) (manufacturer).
- **Torque:** 181.4 N·m @ 7500 rpm (Japan, 1995) [Honda VTEC history, B18C](https://www.honda.co.jp/sportscar/vtec_history/B18C/) (manufacturer). Honda gives 18.5 kgm, converted here. The 1998 version is listed at 186 N·m at 6,200 rpm.
- **Displacement:** 1797 cc (Japan, 1995) [Honda VTEC history, B18C](https://www.honda.co.jp/sportscar/vtec_history/B18C/) (manufacturer).
- **Bore × stroke:** 81.0 × 87.2 mm (Japan, 1995) [Honda VTEC history, B18C](https://www.honda.co.jp/sportscar/vtec_history/B18C/) (manufacturer).
- **Firing order:** 1-3-4-2 (All, 1995) [Haltech, Honda B series engine](https://support.haltech.com/portal/en/kb/articles/b-series), [Cars Counsel, B series firing order](https://carscounsel.com/b-series-firing-order/).
- **Redline:** 8400 rpm (Japan, 1995) [Honda engine technology, B18C Type R](https://global.honda/jp/tech/engine/car/B18C_integratyper_vtec/) (manufacturer). Honda's maximum allowed engine speed.
- **Fact:** Honda developed about 60 parts for the Type R version alone. [Honda engine technology, B18C Type R](https://global.honda/jp/tech/engine/car/B18C_integratyper_vtec/) (manufacturer).

## K20A

Honda Integra Type R (DC5)

- **Power:** 220 PS @ 8000 rpm (Japan, 2001) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-HONDA/car-INTEGRA/200107/2003368/), [Wikipedia, Honda K engine](https://en.wikipedia.org/wiki/Honda_K_engine).
- **Torque:** 206.0 N·m @ 7000 rpm (Japan, 2001) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-HONDA/car-INTEGRA/200107/2003368/), [Wikipedia, Honda K engine](https://en.wikipedia.org/wiki/Honda_K_engine).
- **Displacement:** 1998 cc (Japan, 2001) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-HONDA/car-INTEGRA/200107/2003368/), [Wikipedia, Honda K engine](https://en.wikipedia.org/wiki/Honda_K_engine).
- **Bore × stroke:** 86.0 × 86.0 mm (Japan, 2001) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-HONDA/car-INTEGRA/200107/2003368/), [Wikipedia, Honda K engine](https://en.wikipedia.org/wiki/Honda_K_engine).
- **Firing order:** 1-3-4-2 (All, 2001) [Haltech, Honda K series engine](https://support.haltech.com/portal/en/kb/articles/thomas-te), [REREV, Honda K20A firing order](https://rerev.com/firing-orders/honda/2-0l-i-vtec/). Conflict: MotorReviewer prints 1-3-2-4.
- **Redline:** 8400 rpm (Japan, 2001) [Wikipedia, Honda K engine](https://en.wikipedia.org/wiki/Honda_K_engine), [Jalopnik, highest-revving four-cylinders](https://jalopnik.com/2348520/highest-revving-4-cylinder-engines-production-cars). The fuel cut is at 8,600 rpm.
- **Fact:** Redlines at 8,400 rpm. The fuel is cut just above that, at 8,600. [Wikipedia, Honda K engine](https://en.wikipedia.org/wiki/Honda_K_engine), [Jalopnik, highest-revving four-cylinders](https://jalopnik.com/2348520/highest-revving-4-cylinder-engines-production-cars).

## 13B-REW

Mazda RX-7 Type RS (FD3S)

- **Power:** 280 PS @ 6500 rpm (Japan, 2000) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-MAZDA/car-RX7/200010/2502436/), [Wikipedia, Mazda RX-7](https://en.wikipedia.org/wiki/Mazda_RX-7). Earlier FD3S cars were listed at 255 and 265 PS.
- **Torque:** 314.0 N·m @ 5000 rpm (Japan, 2000) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-MAZDA/car-RX7/200010/2502436/), [Wikipedia, Mazda RX-7](https://en.wikipedia.org/wiki/Mazda_RX-7).
- **Displacement:** 1308 cc (Japan, 2000) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-MAZDA/car-RX7/200010/2502436/), [Wikipedia, Mazda Wankel engine](https://en.wikipedia.org/wiki/Mazda_Wankel_engine).
- **Firing order:** 1-2 (All, 1995) [Haltech, Rotary engine](https://support.haltech.com/portal/en/kb/articles/tuning-rotary-engines), [FuelTech, rotary engine setup guide](https://cdn.shopify.com/s/files/1/0013/0698/4500/files/How_to_Setup_Rotary_Engine_with_FuelTech_ECU_ENG-0.pdf).
- **Redline:** 8000 rpm (Not stated, 1993) [Driving Line, stock 1993 RX-7 R1](https://www.drivingline.com/articles/looking-back-driving-a-bone-stock-1993-mazda-rx-7-r1/), [Drifted, 13B engine guide](https://drifted.com/13b-engine), [Octane, RX-7 FD guide](https://www.octanevehicles.com/guides/mazda-rx-7-fd). Conflicts: evo quotes 7,000 rpm for UK cars, and Best Car says the warning buzzer sounds near 7,600.
- **Fact:** Called a 1.3 L, but breathes like a 2.6 L: rotors fire every turn. [Jalopnik, how to measure a rotary](https://jalopnik.com/2070903/rotary-displacement-vs-piston-engine-math/), [Wikipedia, Mazda Wankel engine](https://en.wikipedia.org/wiki/Mazda_Wankel_engine).

## C30A

Honda NSX (NA1)

- **Power:** 280 PS @ 7300 rpm (Japan, 1990) [Honda engine technology, C30A](https://global.honda/jp/tech/engine/car/C30A_NSX_vtec_DOHC/) (manufacturer). Manual cars. The automatic made 265 PS at 6,800 rpm.
- **Torque:** 294.2 N·m @ 5400 rpm (Japan, 1990) [Honda engine technology, C30A](https://global.honda/jp/tech/engine/car/C30A_NSX_vtec_DOHC/) (manufacturer). Honda gives 30.0 kgm, converted here.
- **Displacement:** 2977 cc (Japan, 1990) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-HONDA/car-NSX/199009/2002128/), [Wikipedia, Honda C engine](https://en.wikipedia.org/wiki/Honda_C_engine).
- **Bore × stroke:** 90.0 × 78.0 mm (Japan, 1990) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-HONDA/car-NSX/199009/2002128/), [Wikipedia, Honda C engine](https://en.wikipedia.org/wiki/Honda_C_engine).
- **Firing order:** 1-4-2-5-3-6 (USA, 1991) [Acura NSX 1991 factory manual (reprint)](https://workshop-manuals.com/acura/nsx/v6-3.0l_dohc/powertrain_management/tune-up_and_engine_performance_checks/firing_order/component_information/specifications/) (manufacturer).
- **Redline:** 8000 rpm (Japan, 1990) [Honda engine technology, C30A](https://global.honda/jp/tech/engine/car/C30A_NSX_vtec_DOHC/) (manufacturer). Manual cars. The automatic's red zone starts at 7,500 rpm.
- **Fact:** First mass-produced car engine with titanium connecting rods. [Honda engine technology, C30A](https://global.honda/jp/tech/engine/car/C30A_NSX_vtec_DOHC/) (manufacturer), [Wikipedia, Honda C engine](https://en.wikipedia.org/wiki/Honda_C_engine).

## EJ207

Subaru Impreza WRX STI (GDB)

- **Power:** 280 PS @ 6400 rpm (Japan, 2005) [221616.com, Impreza WRX STI Dec 2005](https://221616.com/catalog/subaru/impreza/199211_200706/10031522/), [carsales, 2005 Impreza WRX STI](https://www.carsales.com.au/research/subaru/impreza/2005/wrx-sti/275aec5c-e8c3-498a-97fa-8b5b7c19a794/).
- **Torque:** 422.0 N·m @ 4400 rpm (Japan, 2005) [221616.com, Impreza WRX STI Dec 2005](https://221616.com/catalog/subaru/impreza/199211_200706/10031522/), [carsales, 2005 Impreza WRX STI](https://www.carsales.com.au/research/subaru/impreza/2005/wrx-sti/275aec5c-e8c3-498a-97fa-8b5b7c19a794/). Listed at 373 N·m in 2000 and 412 N·m in 2004.
- **Displacement:** 1994 cc (Japan, 2000) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-SUBARU/car-IMPREZA_WRX/200010/4502349/), [MotorReviewer, Subaru EJ20](https://www.motorreviewer.com/engine.php?engine_id=56).
- **Bore × stroke:** 92.0 × 75.0 mm (Japan, 2000) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-SUBARU/car-IMPREZA_WRX/200010/4502349/), [MotorReviewer, Subaru EJ20](https://www.motorreviewer.com/engine.php?engine_id=56).
- **Firing order:** 1-3-2-4 (All, 2005) [Wikipedia, Subaru EJ engine](https://en.wikipedia.org/wiki/Subaru_EJ_engine), [MotorReviewer, Subaru EJ20](https://www.motorreviewer.com/engine.php?engine_id=56).
- **Redline:** 8000 rpm (Japan, 2005) [Wikipedia, Subaru EJ engine](https://en.wikipedia.org/wiki/Subaru_EJ_engine), [Engine Tech Specs, EJ207](https://www.enginetechspecs.com/subaru_ej207_technical_data.html). This is the factory rev limit. Conflict: GoAuto saw 7,500 rpm on the 2002 Australian car's tachometer.
- **Fact:** Torque rose from 373 N·m in 2000 to 422 N·m at the end of 2005. [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-SUBARU/car-IMPREZA_WRX/200010/4502349/), [221616.com, Impreza WRX STI Dec 2005](https://221616.com/catalog/subaru/impreza/199211_200706/10031522/).

## RB26DETT

Nissan Skyline GT-R (BNR34)

- **Power:** 280 PS @ 6800 rpm (Japan, 2000) [Nissan Heritage Collection, No. 280](https://www.nissan-global.com/EN/HERITAGE_COLLECTION/280_skyline_gt-r_v-spec_ii.html) (manufacturer).
- **Torque:** 392.0 N·m @ 4400 rpm (Japan, 2000) [Nissan Heritage Collection, No. 280](https://www.nissan-global.com/EN/HERITAGE_COLLECTION/280_skyline_gt-r_v-spec_ii.html) (manufacturer). The R32 GT-R was listed at 353 N·m and the R33 at 368 N·m.
- **Displacement:** 2568 cc (Japan, 2000) [Nissan Heritage Collection, No. 280](https://www.nissan-global.com/EN/HERITAGE_COLLECTION/280_skyline_gt-r_v-spec_ii.html) (manufacturer).
- **Bore × stroke:** 86.0 × 73.7 mm (Japan, 2000) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-NISSAN/car-SKYLINE/200010/1505772/), [Wikipedia, Nissan RB engine](https://en.wikipedia.org/wiki/Nissan_RB_engine).
- **Firing order:** 1-5-3-6-2-4 (All, 2000) [Haltech, RB20/25/26 engine](https://support.haltech.com/portal/en/kb/articles/rb-engine), [Cars Counsel, RB26 firing order](https://carscounsel.com/rb26-firing-order/).
- **Redline:** 8000 rpm (Not stated, 1999) [JB Skyline, R34 GT-R specifications](https://www.jbskyline.net/r34/gtr/specs/), [supercars.net, 1999 Skyline GT-R](https://www.supercars.net/blog/1999-nissan-skyline-gtr/), [8020 Automotive, RB26DETT guide](https://8020automotive.com/nissan-rb26dett-engine-guide/).
- **Fact:** Stayed at 280 PS for its whole life while torque rose 353 to 392 N·m. [Nissan Heritage Collection, No. 280](https://www.nissan-global.com/EN/HERITAGE_COLLECTION/280_skyline_gt-r_v-spec_ii.html) (manufacturer), [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-NISSAN/car-SKYLINE/200010/1505772/).

## 4A-GE

Toyota Sprinter Trueno (AE86)

- **Power:** 130 PS @ 6600 rpm (Japan, 1983) [Toyota 75 years, Corolla Levin](https://www.toyota-global.com/company/history_of_toyota/75years/vehicle_lineage/car/id60003763/) (manufacturer).
- **Torque:** 149.0 N·m @ 5200 rpm (Japan, 1983) [Kuruma News, Levin and Trueno](https://kuruma-news.jp/post/248367/2), [Wikipedia, Toyota AE86](https://en.wikipedia.org/wiki/Toyota_AE86). A gross figure, given as 15.2 kgm.
- **Displacement:** 1587 cc (Japan, 1983) [Toyota 75 years, Corolla Levin](https://www.toyota-global.com/company/history_of_toyota/75years/vehicle_lineage/car/id60003763/) (manufacturer).
- **Bore × stroke:** 81.0 × 77.0 mm (Japan, 1983) [Drifted, 4A-GE guide](https://www.drifted.com/4age/), [Wikipedia, Toyota A engine](https://en.wikipedia.org/wiki/Toyota_A_engine).
- **Firing order:** 1-3-4-2 (All, 1983) [Cars Counsel, 4A-GE firing order](https://carscounsel.com/4age-firing-order/), [Toyota 4A engine manual on ManualsLib](https://www.manualslib.com/manual/1556046/Toyota-4a-F.html?page=6).
- **Redline:** 7600 rpm (Not stated, 1983) [Drifted, 4A-GE guide](https://www.drifted.com/4age/), [Wikipedia, Toyota A engine](https://en.wikipedia.org/wiki/Toyota_A_engine). Conflict: Wikipedia's AE86 page puts the US tachometer's red mark at 7,500 rpm.
- **Fact:** The 130 PS is a gross figure, so it reads higher than a net rating. [Toyota 75 years, Corolla Levin](https://www.toyota-global.com/company/history_of_toyota/75years/vehicle_lineage/car/id60003763/) (manufacturer), [Wikipedia, Toyota AE86](https://en.wikipedia.org/wiki/Toyota_AE86).

## 1JZ-GTE

Toyota Chaser Tourer V (JZX100)

- **Power:** 280 PS @ 6200 rpm (Japan, 1996) [Toyota catalogue (toyota.jp)](https://toyota.jp/ucar/catalog/brand-TOYOTA/car-CHASER/199609/1001341/) (manufacturer).
- **Torque:** 378.0 N·m @ 2400 rpm (Japan, 1996) [Toyota catalogue (toyota.jp)](https://toyota.jp/ucar/catalog/brand-TOYOTA/car-CHASER/199609/1001341/) (manufacturer). The earlier twin-turbo version is listed at 363 N·m at 4,800 rpm.
- **Displacement:** 2491 cc (Japan, 1996) [Toyota catalogue (toyota.jp)](https://toyota.jp/ucar/catalog/brand-TOYOTA/car-CHASER/199609/1001341/) (manufacturer).
- **Bore × stroke:** 86.0 × 71.5 mm (Japan, 1996) [Toyota catalogue (toyota.jp)](https://toyota.jp/ucar/catalog/brand-TOYOTA/car-CHASER/199609/1001341/) (manufacturer).
- **Firing order:** 1-5-3-6-2-4 (All, 1996) [MotorReviewer, Toyota 1JZ](https://www.motorreviewer.com/engine.php?engine_id=148), [Goleby's Parts, Haltech 1JZ/2JZ technical information](https://golebysparts.au/blogs/technical/haltech-1jz-2jz-technical-information), [Engine-Specs.net, 1JZ-GTE](https://www.engine-specs.net/toyota/1jz-gte.html).
- **Redline:** 7000 rpm (Not stated, 1996) [Driver Motorsports, Chaser JZX100 guide](https://www.drivermotorsports.com/toyota-chaser-tourer-v-jzx100-for-sale-specs-guide), [Project JDM, 1JZ-GTE](https://projectjdm.org/blog/engine-1jz-gte-deep-dive), [8020 Automotive, 1JZ-GTE guide](https://8020automotive.com/toyota-1jz-gte-engine-complete-guide/).
- **Fact:** In 1996 it swapped two small turbos for one and gained 15 N·m. [Toyota catalogue (toyota.jp)](https://toyota.jp/ucar/catalog/brand-TOYOTA/car-CHASER/199609/1001341/) (manufacturer), [Wikipedia, Toyota JZ engine](https://en.wikipedia.org/wiki/Toyota_JZ_engine).

## 20B-REW

Mazda Eunos Cosmo Type S

- **Power:** 280 PS @ 6500 rpm (Japan, 1991) [Best Car, Eunos Cosmo used-car guide](https://bestcarweb.jp/usedcar/255888), [auto-data.net, Mazda Cosmo 20B-REW](https://auto-data.net/en/mazda-cosmo-jc-2.0-20b-rew-280hp-11250).
- **Torque:** 402.0 N·m @ 3000 rpm (Japan, 1991) [Best Car, Eunos Cosmo used-car guide](https://bestcarweb.jp/usedcar/255888), [auto-data.net, Mazda Cosmo 20B-REW](https://auto-data.net/en/mazda-cosmo-jc-2.0-20b-rew-280hp-11250). Conflict: Project JDM gives 407 N·m.
- **Displacement:** 1962 cc (Japan, 1991) [Best Car, Eunos Cosmo used-car guide](https://bestcarweb.jp/usedcar/255888), [Drifted, 20B engine guide](https://www.drifted.com/20b-engine/).
- **Firing order:** 1-2-3 (All, 1991) [Haltech, Rotary engine](https://support.haltech.com/portal/en/kb/articles/tuning-rotary-engines), [FuelTech, rotary engine setup guide](https://cdn.shopify.com/s/files/1/0013/0698/4500/files/How_to_Setup_Rotary_Engine_with_FuelTech_ECU_ENG-0.pdf).
- **Redline:** 7000 rpm (Not stated, 1991) [Drifted, 20B engine guide](https://www.drifted.com/20b-engine/), [Project JDM, 20B-REW](https://projectjdm.org/blog/engine-20b-rew-deep-dive).
- **Fact:** The only three-rotor engine Mazda ever sold in a road car. [Jalopnik, why Mazda built the 20B](https://jalopnik.com/2070727/why-mazda-built-three-rotor-20b-engine/), [Wikipedia, Eunos Cosmo](https://en.wikipedia.org/wiki/Eunos_Cosmo).

## 3M

Toyota 2000GT (MF10)

- **Power:** 150 PS @ 6600 rpm (Japan, 1967) [Motor Fan archive, Toyota 2000GT](https://car.motor-fan.jp/article/10019557), [Supercar Nostalgia, Toyota 2000GT](https://supercarnostalgia.com/blog/toyota-2000-gt), [Wikipedia, Toyota 2000GT](https://en.wikipedia.org/wiki/Toyota_2000GT).
- **Torque:** 175.0 N·m @ 5000 rpm (Japan, 1967) [Motor Fan archive, Toyota 2000GT](https://car.motor-fan.jp/article/10019557), [Wikipedia, Toyota 2000GT](https://en.wikipedia.org/wiki/Toyota_2000GT). Motor Fan gives 18.0 kgm (176.5 N·m).
- **Displacement:** 1988 cc (Japan, 1967) [Supercar Nostalgia, Toyota 2000GT](https://supercarnostalgia.com/blog/toyota-2000-gt), [Wikipedia, Toyota M engine](https://en.wikipedia.org/wiki/Toyota_M_engine).
- **Bore × stroke:** 75.0 × 75.0 mm (Japan, 1967) [Supercar Nostalgia, Toyota 2000GT](https://supercarnostalgia.com/blog/toyota-2000-gt), [Wikipedia, Toyota M engine](https://en.wikipedia.org/wiki/Toyota_M_engine).
- **Redline:** 7000 rpm (Not stated, 1967) [Motor Fan, the 3M engine](https://motor-fan.jp/article/113788/), [evo, Toyota 2000GT](https://www.evo.co.uk/toyota/2000gt). Conflict: AutoZine says 7,500 rpm.
- **Not confirmed: firing order.** No source for the 3M itself was found.
- **Fact:** Yamaha designed its twin-cam head, set on a Toyota Crown engine block. [Motor Fan, the 3M engine](https://motor-fan.jp/article/113788/), [Wikipedia, Toyota M engine](https://en.wikipedia.org/wiki/Toyota_M_engine).

## 4B11T

Mitsubishi Lancer Evolution X GSR

- **Power:** 280 PS @ 6500 rpm (Japan, 2007) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-MITSUBISHI/car-LANCER/200710/10043442/), [Wikipedia, Mitsubishi 4B1 engine](https://en.wikipedia.org/wiki/Mitsubishi_4B1_engine). 300 PS from October 2008.
- **Torque:** 422.0 N·m @ 3500 rpm (Japan, 2007) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-MITSUBISHI/car-LANCER/200710/10043442/), [Wikipedia, Mitsubishi 4B1 engine](https://en.wikipedia.org/wiki/Mitsubishi_4B1_engine).
- **Displacement:** 1998 cc (Japan, 2007) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-MITSUBISHI/car-LANCER/200710/10043442/), [Wikipedia, Mitsubishi 4B1 engine](https://en.wikipedia.org/wiki/Mitsubishi_4B1_engine).
- **Bore × stroke:** 86.0 × 86.0 mm (Japan, 2007) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-MITSUBISHI/car-LANCER/200710/10043442/), [Wikipedia, Mitsubishi 4B1 engine](https://en.wikipedia.org/wiki/Mitsubishi_4B1_engine).
- **Firing order:** 1-3-4-2 (All, 2007) [MotorReviewer, Mitsubishi 4B11T](https://www.motorreviewer.com/engine.php?engine_id=124), [Wikipedia, Firing order (inline-fours)](https://en.wikipedia.org/wiki/Firing_order).
- **Redline:** 7000 rpm (Not stated, 2008) [Wikipedia, Mitsubishi 4B1 engine](https://en.wikipedia.org/wiki/Mitsubishi_4B1_engine), [Auto Car, 2008 Mitsubishi Lancer Evolution](https://new-auto-car-collection.blogspot.com/2011/06/auto-car-2008-mitsubishi-lancer.html). The fuel cut is at 7,600 rpm.
- **Fact:** Its aluminium block made it lighter than the 4G63T it replaced. [Wikipedia, Mitsubishi 4B1 engine](https://en.wikipedia.org/wiki/Mitsubishi_4B1_engine), [MotorReviewer, Mitsubishi 4B11T](https://www.motorreviewer.com/engine.php?engine_id=124).

## 4G63T

Mitsubishi Lancer Evolution IX GSR

- **Power:** 280 PS @ 6500 rpm (Japan, 2005) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-MITSUBISHI/car-LANCER/200503/10026561/), [Wikipedia, Mitsubishi Lancer Evolution](https://en.wikipedia.org/wiki/Mitsubishi_Lancer_Evolution).
- **Torque:** 400.0 N·m @ 3000 rpm (Japan, 2005) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-MITSUBISHI/car-LANCER/200503/10026561/), [Wikipedia, Mitsubishi Lancer Evolution](https://en.wikipedia.org/wiki/Mitsubishi_Lancer_Evolution). The RS and GT are listed at 407 N·m.
- **Displacement:** 1997 cc (Japan, 2005) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-MITSUBISHI/car-LANCER/200503/10026561/), [Wikipedia, Mitsubishi Lancer Evolution](https://en.wikipedia.org/wiki/Mitsubishi_Lancer_Evolution).
- **Bore × stroke:** 85.0 × 88.0 mm (Japan, 2005) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-MITSUBISHI/car-LANCER/200503/10026561/), [MotorReviewer, Mitsubishi 4G63T](https://www.motorreviewer.com/engine.php?engine_id=123).
- **Firing order:** 1-3-4-2 (All, 2005) [Haltech, 4G63 engine](https://support.haltech.com/portal/en/kb/articles/4g63-engine), [MotorReviewer, Mitsubishi 4G63T](https://www.motorreviewer.com/engine.php?engine_id=123).
- **Redline:** 7000 rpm (Australia, USA, 2005) [carsales, Lancer Evolution IX road test](https://www.carsales.com.au/editorial/details/mitsubishi-lancer-evolution-ix-1207), [supercars.net, 2005 Evolution VIII MR](https://www.supercars.net/blog/2005-mitsubishi-lancer-evolution-viii-mr/).
- **Fact:** Torque grew from 309 N·m in the first Evolution to 400 N·m here. [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-MITSUBISHI/car-LANCER/200503/10026561/), [Wikipedia, Mitsubishi Lancer Evolution](https://en.wikipedia.org/wiki/Mitsubishi_Lancer_Evolution).

## 6G72

Mitsubishi GTO Twin Turbo

- **Power:** 280 PS @ 6000 rpm (Japan, 1993) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-MITSUBISHI/car-GTO/199308/4004168/), [Wikipedia, Mitsubishi GTO](https://en.wikipedia.org/wiki/Mitsubishi_GTO).
- **Torque:** 426.6 N·m @ 2500 rpm (Japan, 1993) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-MITSUBISHI/car-GTO/199308/4004168/), [Wikipedia, Mitsubishi GTO](https://en.wikipedia.org/wiki/Mitsubishi_GTO). 416.8 N·m before the 1993 update.
- **Displacement:** 2972 cc (Japan, 1993) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-MITSUBISHI/car-GTO/199308/4004168/), [Wikipedia, Mitsubishi 6G7 engine](https://en.wikipedia.org/wiki/Mitsubishi_6G7_engine).
- **Bore × stroke:** 91.1 × 76.0 mm (Japan, 1993) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-MITSUBISHI/car-GTO/199308/4004168/), [Wikipedia, Mitsubishi 6G7 engine](https://en.wikipedia.org/wiki/Mitsubishi_6G7_engine).
- **Firing order:** 1-2-3-4-5-6 (All, 1993) [MotorReviewer, Mitsubishi 6G72](https://www.motorreviewer.com/engine.php?engine_id=204), [Wikipedia, Mitsubishi 6G7 engine](https://en.wikipedia.org/wiki/Mitsubishi_6G7_engine).
- **Redline:** 7000 rpm (USA, 1993) [3000GT owner site, GTO and 3000GT specifications](https://vshod7.wixsite.com/mitsubishi-3000gt/specs), [Machines With Souls, 3000GT VR-4 review](https://machineswithsouls.com/mitsubishi-3000gt-review/). Conflict: one owner on GTPlanet reads 6,500 rpm on the tachometer.
- **Fact:** In 1993 torque rose by 10 N·m, but the power figure stayed at 280 PS. [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-MITSUBISHI/car-GTO/199308/4004168/), [Wikipedia, Mitsubishi GTO](https://en.wikipedia.org/wiki/Mitsubishi_GTO).

## RB25DET

Nissan Skyline 25GT Turbo (ER34)

- **Power:** 280 PS @ 6400 rpm (Japan, 1998) [Nissan Heritage Collection, No. 492](https://www.nissan-global.com/EN/HERITAGE_COLLECTION/492_skyline_25gt_turbo.html) (manufacturer).
- **Torque:** 343.0 N·m @ 3200 rpm (Japan, 1998) [Nissan Heritage Collection, No. 492](https://www.nissan-global.com/EN/HERITAGE_COLLECTION/492_skyline_25gt_turbo.html) (manufacturer), [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-NISSAN/car-SKYLINE/199805/1501407/). Nissan's page has a typing error (43 N·m), but its 35.0 kgm equals 343 N·m.
- **Displacement:** 2498 cc (Japan, 1998) [Nissan Heritage Collection, No. 492](https://www.nissan-global.com/EN/HERITAGE_COLLECTION/492_skyline_25gt_turbo.html) (manufacturer).
- **Bore × stroke:** 86.0 × 71.7 mm (Japan, 1998) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-NISSAN/car-SKYLINE/199805/1501407/), [Wikipedia, Nissan RB engine](https://en.wikipedia.org/wiki/Nissan_RB_engine).
- **Firing order:** 1-5-3-6-2-4 (All, 1998) [Haltech, RB20/25/26 engine](https://support.haltech.com/portal/en/kb/articles/rb-engine), [Cars Counsel, RB26 firing order](https://carscounsel.com/rb26-firing-order/).
- **Redline:** 7000 rpm (Not stated, 1995) [TorqueCars, RB25 guide](https://www.torquecars.com/nissan/rb25-tuning.php), [SAU Community, R33 rev limit thread](https://www.sau.com.au/forums/topic/189659-stock-rev-limit-on-r33-rb25det/). Both describe the earlier R33 version. Owners report rev limits from 6,900 to 7,500 rpm.
- **Fact:** Nissan gave it the same 280 PS rating as the GT-R's bigger RB26DETT. [Nissan Heritage Collection, No. 492](https://www.nissan-global.com/EN/HERITAGE_COLLECTION/492_skyline_25gt_turbo.html) (manufacturer), [Nissan Heritage Collection, No. 280](https://www.nissan-global.com/EN/HERITAGE_COLLECTION/280_skyline_gt-r_v-spec_ii.html) (manufacturer).

## VG30DETT

Nissan Fairlady Z 300ZX (Z32)

- **Power:** 280 PS @ 6400 rpm (Japan, 1989) [Nissan Heritage Collection, No. 402](https://www.nissan-global.com/EN/HERITAGE_COLLECTION/402_fairladyz_2by2_300zx_twin-turbo.html) (manufacturer).
- **Torque:** 388.0 N·m @ 3600 rpm (Japan, 1989) [Nissan Heritage Collection, No. 402](https://www.nissan-global.com/EN/HERITAGE_COLLECTION/402_fairladyz_2by2_300zx_twin-turbo.html) (manufacturer).
- **Displacement:** 2960 cc (Japan, 1989) [Nissan Heritage Collection, No. 402](https://www.nissan-global.com/EN/HERITAGE_COLLECTION/402_fairladyz_2by2_300zx_twin-turbo.html) (manufacturer).
- **Bore × stroke:** 87.0 × 83.0 mm (Japan, 1989) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-NISSAN/car-FAIRLADY_Z/198907/1501071/), [Wikipedia, Nissan VG engine](https://en.wikipedia.org/wiki/Nissan_VG_engine).
- **Firing order:** 1-2-3-4-5-6 (USA, 1993) [Nissan 300ZX 1993 factory manual (reprint)](https://workshop-manuals.com/nissan/300zx/v6-2960cc_dohc_turbo_(vg30dett)/powertrain_management/tune-up_and_engine_performance_checks/firing_order/component_information/specifications/) (manufacturer), [Engine-Specs.net, VG30DETT](https://www.engine-specs.net/nissan/vg30dett.html).
- **Redline:** 7000 rpm (Not stated, 1990) [MOTRS, 300ZX (Z32) specifications](https://motrs.au/nissan/300zx-z32/specs/), [Project JDM, VG30DETT](https://projectjdm.org/performance-parts/engine-vg30dett-deep-dive), [CarSpot, 300ZX Z32](https://carspotapp.com/cars/nissan/300zx-z32/).
- **Fact:** The same car was also sold without turbos, using the VG30DE engine. [Nissan Heritage Collection, No. 402](https://www.nissan-global.com/EN/HERITAGE_COLLECTION/402_fairladyz_2by2_300zx_twin-turbo.html) (manufacturer).

## VR38DETT

Nissan GT-R (R35)

- **Power:** 480 PS @ 6400 rpm (Japan, 2007) [Nissan Heritage Collection, No. 418](https://www.nissan-global.com/EN/HERITAGE_COLLECTION/418_nissan_gt-r.html) (manufacturer).
- **Torque:** 588.0 N·m @ 3200 rpm (Japan, 2007) [Nissan Heritage Collection, No. 418](https://www.nissan-global.com/EN/HERITAGE_COLLECTION/418_nissan_gt-r.html) (manufacturer). Holds this torque up to 5,200 rpm.
- **Displacement:** 3799 cc (Japan, 2007) [Nissan Heritage Collection, No. 418](https://www.nissan-global.com/EN/HERITAGE_COLLECTION/418_nissan_gt-r.html) (manufacturer).
- **Bore × stroke:** 95.5 × 88.4 mm (Japan, 2007) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-NISSAN/car-GTR/200712/10043801/), [MotorReviewer, Nissan VR38DETT](https://www.motorreviewer.com/engine.php?engine_id=62).
- **Firing order:** 1-2-3-4-5-6 (All, 2007) [MotorReviewer, Nissan VR38DETT](https://www.motorreviewer.com/engine.php?engine_id=62), [REREV, Nissan 3.8L firing order](https://rerev.com/firing-orders/nissan/3-8l/).
- **Redline:** 7000 rpm (Not stated, 2007) [Wikipedia, Nissan GT-R](https://en.wikipedia.org/wiki/Nissan_GT-R), [DSPORT, 2010 GT-R spec sheet](https://dsportmag.com/the-cars/features/a-street-car-named-desire-chris-phans-2010-nissan-gt-r-is-built-from-the-outside-in/2). Raised to 7,100 rpm for the 2016 update.
- **Fact:** Grew from 480 PS in 2007 to 570 PS in the 2016 update. [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-NISSAN/car-GTR/200712/10043801/), [Wikipedia, Nissan GT-R](https://en.wikipedia.org/wiki/Nissan_GT-R).

## 2JZ-GTE

Toyota Supra RZ (JZA80)

- **Power:** 280 PS @ 5600 rpm (Japan, 1997) [Toyota catalogue (toyota.jp)](https://toyota.jp/ucar/catalog/brand-TOYOTA/car-SUPRA/199708/1000971/) (manufacturer).
- **Torque:** 451.1 N·m @ 3600 rpm (Japan, 1997) [Toyota catalogue (toyota.jp)](https://toyota.jp/ucar/catalog/brand-TOYOTA/car-SUPRA/199708/1000971/) (manufacturer). Cars built before August 1997 (no VVT-i) are listed at 431.5 N·m.
- **Displacement:** 2997 cc (Japan, 1997) [Toyota catalogue (toyota.jp)](https://toyota.jp/ucar/catalog/brand-TOYOTA/car-SUPRA/199708/1000971/) (manufacturer).
- **Bore × stroke:** 86.0 × 86.0 mm (Japan, 1997) [Toyota catalogue (toyota.jp)](https://toyota.jp/ucar/catalog/brand-TOYOTA/car-SUPRA/199708/1000971/) (manufacturer).
- **Firing order:** 1-5-3-6-2-4 (All, 1997) [DIYAutoTune, MegaSquirt for the Mk4 Supra](https://www.diyautotune.com/support/technical-articles/install/how-to-megasquirt-your-toyota-supra-mk-4/), [MotorReviewer, Toyota 2JZ](https://www.motorreviewer.com/engine.php?engine_id=147), [Goleby's Parts, Haltech 1JZ/2JZ technical information](https://golebysparts.au/blogs/technical/haltech-1jz-2jz-technical-information).
- **Redline:** 6800 rpm (Not stated, 1997) [Car Tips Daily, 2JZ engine specs](https://cartipsdaily.com/2jz-engine-specs), [ClubLexus, 2JZ redline thread quoting Supra owners](https://clublexus.com/forums/performance-and-maintenance/44204-2jzge-redline.html). No Toyota document found. Owners report the fuel cut anywhere from 6,800 to 7,200 rpm.
- **Idle:** 650 rpm (USA, 1997) [Toyota 1997 Supra repair manual RM502U, p. EM-11](https://personal.tcu.edu/blucas/carstuff/supra/misc/Supra1997Manual/Engine.pdf) (manufacturer).
- **Fact:** Toyota rated it at 280 PS in Japan, but 320 hp in the United States. [Toyota catalogue (toyota.jp)](https://toyota.jp/ucar/catalog/brand-TOYOTA/car-SUPRA/199708/1000971/) (manufacturer), [Toyota 1997 New Car Features, p. 125](https://personal.tcu.edu/blucas/carstuff/supra/misc/Supra1997Manual/1997%20New%20Car%20Features.pdf) (manufacturer).

## EG33

Subaru Alcyone SVX

- **Power:** 240 PS @ 6000 rpm (Japan, 1991) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-SUBARU/car-ALCYONE_SVX/199109/4500997/), [legacypic.uk, first generation Alcyone SVX](https://legacypic.uk/car/specs.php?id=504).
- **Torque:** 308.9 N·m @ 4800 rpm (Japan, 1991) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-SUBARU/car-ALCYONE_SVX/199109/4500997/), [legacypic.uk, first generation Alcyone SVX](https://legacypic.uk/car/specs.php?id=504). Conflict: Wikipedia puts the torque peak at 4,000 rpm.
- **Displacement:** 3318 cc (Japan, 1991) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-SUBARU/car-ALCYONE_SVX/199109/4500997/), [Wikipedia, Subaru six-cylinder engines](https://en.wikipedia.org/wiki/Subaru_six-cylinder_engines).
- **Bore × stroke:** 96.9 × 75.0 mm (Japan, 1991) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-SUBARU/car-ALCYONE_SVX/199109/4500997/), [Wikipedia, Subaru six-cylinder engines](https://en.wikipedia.org/wiki/Subaru_six-cylinder_engines).
- **Firing order:** 1-6-3-2-5-4 (USA, 1992) [Subaru SVX 1992 factory manual (reprint)](https://workshop-manuals.com/subaru/svx/l6-3.3l_dohc/powertrain_management/tune-up_and_engine_performance_checks/firing_order/component_information/specifications/) (manufacturer).
- **Redline:** 6500 rpm (Not stated, 1992) [Engine Tech Specs, EG33](https://www.enginetechspecs.com/subaru_eg33_technical_data.html), [Subaru SVX World Network, 10,000 rpm engine thread](https://www.subaru-svx.net/forum/archive/index.php/t-60006.html). Conflict: one owner on Grassroots Motorsports says 7,000 rpm.
- **Fact:** Its 96.9 mm bore is the widest of the 25 engines in this program. [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-SUBARU/car-ALCYONE_SVX/199109/4500997/), [Wikipedia, Subaru six-cylinder engines](https://en.wikipedia.org/wiki/Subaru_six-cylinder_engines).

## 3S-GTE

Toyota Celica GT-Four (ST205)

- **Power:** 255 PS @ 6000 rpm (Japan, 1994) [Toyota catalogue (toyota.jp)](https://toyota.jp/ucar/catalog/brand-TOYOTA/car-CELICA/199402/1002193/) (manufacturer).
- **Torque:** 304.0 N·m @ 4000 rpm (Japan, 1994) [Toyota catalogue (toyota.jp)](https://toyota.jp/ucar/catalog/brand-TOYOTA/car-CELICA/199402/1002193/) (manufacturer).
- **Displacement:** 1998 cc (Japan, 1994) [Toyota catalogue (toyota.jp)](https://toyota.jp/ucar/catalog/brand-TOYOTA/car-CELICA/199402/1002193/) (manufacturer).
- **Bore × stroke:** 86.0 × 86.0 mm (Japan, 1994) [Toyota catalogue (toyota.jp)](https://toyota.jp/ucar/catalog/brand-TOYOTA/car-CELICA/199402/1002193/) (manufacturer).
- **Firing order:** 1-3-4-2 (All, 1994) [MotorReviewer, Toyota 3S-GTE](https://www.motorreviewer.com/engine.php?engine_id=152), [Wikipedia, Toyota S engine](https://en.wikipedia.org/wiki/Toyota_S_engine).
- **Not confirmed: redline.** JDM Buy Sell says 7,000 rpm and Project JDM says 7,500.
- **Fact:** The same engine in the MR2 was rated 10 PS lower, at 245 PS. [Toyota catalogue (toyota.jp)](https://toyota.jp/ucar/catalog/brand-TOYOTA/car-CELICA/199402/1002193/) (manufacturer), [Wikipedia, Toyota S engine](https://en.wikipedia.org/wiki/Toyota_S_engine).

## E07A

Honda Beat (PP1)

- **Power:** 64 PS @ 8100 rpm (Japan, 1991) [Honda press release, Beat (May 1991)](https://www.honda.co.jp/news/1991/4910515.html) (manufacturer).
- **Torque:** 59.8 N·m @ 7000 rpm (Japan, 1991) [Honda press release, Beat (May 1991)](https://www.honda.co.jp/news/1991/4910515.html) (manufacturer). Honda gives 6.1 kgm, converted here.
- **Displacement:** 656 cc (Japan, 1991) [Honda press release, Beat (May 1991)](https://www.honda.co.jp/news/1991/4910515.html) (manufacturer).
- **Bore × stroke:** 66.0 × 64.0 mm (Japan, 1991) [Honda press release, Beat (May 1991)](https://www.honda.co.jp/news/1991/4910515.html) (manufacturer).
- **Not confirmed: firing order.** No source was found.
- **Not confirmed: redline.** Sources say 8,000, 8,500 and 9,000 rpm.
- **Fact:** Honda got 64 PS out of 656 cc without fitting a turbo. [Honda press release, Beat (May 1991)](https://www.honda.co.jp/news/1991/4910515.html) (manufacturer).

## S20

Nissan Skyline 2000GT-R (KPGC10)

- **Power:** 160 PS @ 7000 rpm (Japan, 1971) [Nissan Heritage Collection, No. 067](https://www.nissan-global.com/EN/HERITAGE_COLLECTION/067_skyline_2000gt-r.html) (manufacturer).
- **Torque:** 177.0 N·m @ 5600 rpm (Japan, 1971) [Nissan Heritage Collection, No. 067](https://www.nissan-global.com/EN/HERITAGE_COLLECTION/067_skyline_2000gt-r.html) (manufacturer).
- **Displacement:** 1989 cc (Japan, 1971) [Nissan Heritage Collection, No. 067](https://www.nissan-global.com/EN/HERITAGE_COLLECTION/067_skyline_2000gt-r.html) (manufacturer).
- **Bore × stroke:** 82.0 × 62.8 mm (Japan, 1971) [Wikipedia, Nissan S20 engine](https://en.wikipedia.org/wiki/Nissan_S20_engine), [Encycarpedia, 1970 Skyline 2000GT-R](https://www.encycarpedia.com/nissan/70-skyline-hardtop-2000gt-r-hakosuka-coupe).
- **Not confirmed: firing order.** No source for the S20 itself was found.
- **Not confirmed: redline.** Only supercars.net gives one, 7,500 rpm.
- **Fact:** Took the GT-R to 50 touring car wins in under three years. [Nissan Heritage Collection, No. 067](https://www.nissan-global.com/EN/HERITAGE_COLLECTION/067_skyline_2000gt-r.html) (manufacturer).

## SR20DET

Nissan Silvia Spec-R (S15)

- **Power:** 250 PS @ 6400 rpm (Japan, 2000) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-NISSAN/car-SILVIA/200010/1505998/), [Wikipedia, Nissan Silvia](https://en.wikipedia.org/wiki/Nissan_Silvia). Manual cars. The automatic is listed at 225 PS.
- **Torque:** 275.0 N·m @ 4800 rpm (Japan, 2000) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-NISSAN/car-SILVIA/200010/1505998/), [Wikipedia, Nissan Silvia](https://en.wikipedia.org/wiki/Nissan_Silvia).
- **Displacement:** 1998 cc (Japan, 2000) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-NISSAN/car-SILVIA/200010/1505998/), [Wikipedia, Nissan SR engine](https://en.wikipedia.org/wiki/Nissan_SR_engine).
- **Bore × stroke:** 86.0 × 86.0 mm (Japan, 2000) [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-NISSAN/car-SILVIA/200010/1505998/), [Wikipedia, Nissan SR engine](https://en.wikipedia.org/wiki/Nissan_SR_engine).
- **Firing order:** 1-3-4-2 (All, 2000) [Haltech, SR20 engine](https://support.haltech.com/portal/en/kb/articles/sr20-engine), [REREV, Nissan 2.0L firing order](https://rerev.com/firing-orders/nissan/2-0l/), [Nissan 200SX SE-R (SR20DE) factory manual (reprint)](https://workshop-manuals.com/nissan/200sx_se-r/l4-1998cc_2.0l_dohc_mfi_(sr20de)/powertrain_management/tune-up_and_engine_performance_checks/firing_order/component_information/specifications/).
- **Not confirmed: redline.** Motor Matchup says 7,200 rpm, Project JDM 7,400 and Engine Tech Specs 7,500. None of them is Nissan.
- **Fact:** Bore and stroke are both 86 mm, exactly the same as a 2JZ-GTE. [toyota.jp used-car catalogue](https://toyota.jp/ucar/catalog/brand-NISSAN/car-SILVIA/200010/1505998/), [Wikipedia, Nissan SR engine](https://en.wikipedia.org/wiki/Nissan_SR_engine).
