# GTA 5 — Rust City

Fanowski, w pełni proceduralny **homage serii GTA w 3D**, napisany od zera w **Rust** na silniku [Bevy 0.20.1](https://bevyengine.org).
Nie jest to port ani klon GTA V — to własna, mała gra 3D inspirowana klasyczną formułą serii (otwarte miasto, kradzież aut, gwiazdki poszukiwania, misje z budek telefonicznych), z ukłonem w stronę sterowania z GTA III.

Całość gry: kod + grafika generowana proceduralnie z prostych brył. Zero zewnętrznych assetów.

## Co znajdziesz w grze

- **Otwarte miasto** ~480 × 384 m proceduralnie generowane: siatka ulic z dwoma pasami ruchu, kwartały z budynkami (z gzymsami i pasami okien), parki, szpital z czerwonym krzyżem na dachu, przerywane linie na jezdniach.
- **Kradzież aut (carjacking)** — 5 typów aut (sedan, taksówka, van, sportowe coupe, radiowóz). Podchodzisz, wciskasz E, siadasz za kółkiem. Kierowca ucieka, a ty zyskujesz uwagę policji.
- **Ruch uliczny z AI** — auta jeżdżą pasami, skręcają na skrzyżowaniach, hamują przed przeszkodami i pieszymi.
- **Piesi** — spacerują po chodnikach, panikują przy strzałach i pożarach, można ich przejechać (krew, zwłoki, wypadające pieniądze).
- **Poziom poszukiwania 0–5 gwiazdek** — przestępstwa podnoszą poziom; radiowozy z migającymi kogutami ścigają cię, przy 3+ gwiazdkach strzelają z jadących aut, przy zatrzymaniu wysiadają policjanci piesi. Ukryj się, aby gwiazdki zgasły, albo znajdź łapówkę.
- **Walka i szkody** — pistolet (także drive-by z auta), kule, obrażenia, plamy krwi, iskry.
- **Auta się niszczą** — dym, potem ogień, potem **eksplozja** z falą uderzeniową, reakcjami łańcuchowymi, poczerniałym wreckiem i wypaleniem na asfalcie.
- **3 rodzaje misji z budek telefonicznych**: DOSTAWA (dowieźć dowolne auto do beaconu w limicie czasu), RAMPAGE (wystrzelać 12 gangsterów, którzy atakują wręcz), GETAWAY (zrzucić policję z ogona albo przetrwać 60 s).
- **Pickupy**: pieniądze, apteczki, łapówki (−1 gwiazdka), amunicja — z respawnem na stałych miejscach.
- **HUD w stylu GTA**: kasa, gwiazdki, pasek zdrowia, amunicja, wielkie napisy „MISSION PASSED!” i „WASTED”.
- **Minimapa-radar** (kwartały, policja, gang, budki, cel misji) + kamera za plecami postaci z unoszeniem się ponad budynki i trzęsieniem przy eksplozjach.
- **Szpital** — po śmierci budzisz się przy nim, biedniejszy o 200 dolarów.

## Sterowanie (klawiatura, bez myszy — klimat GTA III)

| Klawisz | Pieszo | W aucie |
| --- | --- | --- |
| W / S | ruch przód / tył | gaz / hamulec i cofanie |
| A / D | ruch w lewo / prawo | skręt |
| Shift | sprint | hamulec ręczny (dryf) |
| Spacja | strzał z pistoletu | strzał do przodu (drive-by) |
| E | wejście do auta / wysiadanie | wysiadanie (zwolnij!) |
| Strzałki | obrót kamery | obrót kamery (auto-strojenie za autem) |
| Esc | wyjście z gry | wyjście z gry |

## Jak uruchomić

Wymagany Rust (rustup) i karta graficzna ze sterownikiem Vulkan (Linux/Windows) lub Metal (macOS).

```bash
git clone <adres-repo>
cd "GTA 5"
cargo run --release
```

Pierwsza kompilacja zajmie kilka–kilkanaście minut (Bevy jest spory).
Wersja deweloperska: `cargo run` (już z `opt-level` dobranym pod grywalność).

Uwagi:
- build jest pozbawiony audio (bez zależności ALSA), więc gra jest „niema”,
- na Linuksie potrzebny jest działający X11/XWayland,
- napisy w grze są po angielsku (domyślna czcionka Bevy nie ma polskich znaków).

## Struktura projektu

```
src/
  main.rs       - konfiguracja aplikacji, HUD, minimapa, startup
  util.rs       - matematyka XZ, własny RNG, kolizje, fizyka auta
  state.rs      - wspólne komponenty/zasoby, biblioteki materiałów i meshy
  city.rs       - proceduralne miasto: ulice, budynki, parki, budki, szpital
  cars.rs       - auta: jazda, ruch uliczny, policja, kolizje, eksplozje
  peds.rs       - piesi, policjanci piesi, gangi, zwłoki
  player.rs     - gracz: ruch, kradzież aut, strzelanie, kamera, pickupy
  missions.rs   - misje z budek telefonicznych
```

## Zastrzeżenie

Projekt hobbystyczno-edukacyjny, tworzony „dla zabawy w Rust”. **Nie jest powiązany z Rockstar Games ani Take-Two Interactive** — „Grand Theft Auto”, „GTA” i „GTA V” są znakami towarowymi ich właścicieli. Ta gra nie zawiera żadnych kodów, grafik, modeli, dźwięków ani innych zasobów Rockstar Games; cała zawartość powstaje proceduralnie w czasie działania programu.

Licencja kodu: MIT.
