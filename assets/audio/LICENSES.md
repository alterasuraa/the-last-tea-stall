# Environmental Audio Asset Licenses

All processed environmental audio files in `assets/audio/environment/` are derived from third-party **CC0 1.0 Universal (Public Domain Dedication)** field recordings from Freesound. They remain **CC0 1.0 Universal** (`CC0-1.0`) rather than `GPL-3.0-only`.

All files were prepared offline using **FFmpeg 8.0** (not bundled or used at runtime) with `-vn -ac 1 -ar 24000 -c:a pcm_s16le` (mono, 24,000 Hz, signed 16-bit PCM WAV) and gentle linear edge fades (`afade`), without aggressive normalization or synthetic sound generation.

## Processed Assets

| Processed File | Duration | Size | Processed SHA-256 | Source Extraction (`-ss` / `-t`) | FFmpeg Filters |
| --- | --- | --- | --- | --- | --- |
| `environment/cricket_01.wav` | `2.60 s` | `124,878 B` | `6A3830C64BF528F2CE461581A06570D12582817C25C8603F8DD2058EFD0D5C52` | `522298` (`18.00 s` – `20.60 s`, `2.60 s`) | `afade=t=in:st=0:d=0.08,afade=t=out:st=2.52:d=0.08` |
| `environment/cricket_02.wav` | `2.60 s` | `124,878 B` | `8D294FB17D696865EC68B76610A88E85354289F7E5A593FF5C58C6E108E660C9` | `522298` (`51.00 s` – `53.60 s`, `2.60 s`) | `afade=t=in:st=0:d=0.08,afade=t=out:st=2.52:d=0.08` |
| `environment/cricket_03.wav` | `2.60 s` | `124,878 B` | `0B88D09ECD07278CA11E37927CEF7CD29724C6FB8E198ACE2F81E4087B5BCF14` | `522298` (`115.00 s` – `117.60 s`, `2.60 s`) | `afade=t=in:st=0:d=0.08,afade=t=out:st=2.52:d=0.08` |
| `environment/cricket_04.wav` | `2.80 s` | `134,478 B` | `4703BDE94EA001FC30E162844B7315F386E9F369D75025098253B710F85D8823` | `522298` (`1.50 s` – `4.30 s`, `2.80 s`) | `afade=t=in:st=0:d=0.08,afade=t=out:st=2.72:d=0.08` |
| `environment/cricket_05.wav` | `3.60 s` | `172,878 B` | `AA307BA46B295FDC39748E33F70ADF056671663FE789929E5B236F3398913AF5` | `522298` (`8.50 s` – `12.10 s`, `3.60 s`) | `afade=t=in:st=0:d=0.08,afade=t=out:st=3.52:d=0.08` |
| `environment/cricket_06.wav` | `3.30 s` | `158,478 B` | `2ECE07B60C6A8939892F1EB0D8274E6AAA63C82482BE1E588DE2E4251C27807D` | `522298` (`23.50 s` – `26.80 s`, `3.30 s`) | `afade=t=in:st=0:d=0.08,afade=t=out:st=3.22:d=0.08` |
| `environment/cricket_07.wav` | `4.40 s` | `211,278 B` | `EA384ECE8CE6F02A76D1A39AEE145E8FEC944E88A8D0F2BB9D6A2B90B320C19C` | `522298` (`33.50 s` – `37.90 s`, `4.40 s`) | `afade=t=in:st=0:d=0.08,afade=t=out:st=4.32:d=0.08` |
| `environment/cricket_08.wav` | `2.50 s` | `120,078 B` | `B5D244C97DE8D40B62C31720E0A55AD117C810467E515B84BC862C41E9A6CF19` | `522298` (`41.50 s` – `44.00 s`, `2.50 s`) | `afade=t=in:st=0:d=0.08,afade=t=out:st=2.42:d=0.08` |
| `environment/cricket_09.wav` | `4.20 s` | `201,678 B` | `1CDDB1FD4F178ABAE02D000356CA6D5892BD9B4A531ADD4FE1D09E4FD4687636` | `522298` (`58.00 s` – `62.20 s`, `4.20 s`) | `afade=t=in:st=0:d=0.08,afade=t=out:st=4.12:d=0.08` |
| `environment/cricket_10.wav` | `2.70 s` | `129,678 B` | `329BF5E43A81582262FCFFAEFE12634DA3715F59A2E23910D9981920CBE52E26` | `522298` (`66.50 s` – `69.20 s`, `2.70 s`) | `afade=t=in:st=0:d=0.08,afade=t=out:st=2.62:d=0.08` |
| `environment/cricket_11.wav` | `4.00 s` | `192,078 B` | `0ADC963E515CAAB4E26198D8D5D1F32401EAD70593EFD4CEE60E932020920401` | `522298` (`76.50 s` – `80.50 s`, `4.00 s`) | `afade=t=in:st=0:d=0.08,afade=t=out:st=3.92:d=0.08` |
| `environment/cricket_12.wav` | `3.70 s` | `177,678 B` | `69C16C89086C34A533625439A0A882645BD67C2EAA41051673F17B67F8AE25E7` | `522298` (`84.50 s` – `88.20 s`, `3.70 s`) | `afade=t=in:st=0:d=0.08,afade=t=out:st=3.62:d=0.08` |
| `environment/cricket_13.wav` | `4.50 s` | `216,078 B` | `0D96303C446EB799415A5302869C5E5DEC8851FC3E591083335D4FDCB4172CD6` | `522298` (`101.00 s` – `105.50 s`, `4.50 s`) | `afade=t=in:st=0:d=0.08,afade=t=out:st=4.42:d=0.08` |
| `environment/cricket_14.wav` | `3.10 s` | `148,878 B` | `DABE54C5BEB606BB8DB7BD37555799910ADAFC5EFFEFE6B625C17EF71A7B60E0` | `522298` (`126.00 s` – `129.10 s`, `3.10 s`) | `afade=t=in:st=0:d=0.08,afade=t=out:st=3.02:d=0.08` |
| `environment/cricket_15.wav` | `4.40 s` | `211,278 B` | `B1B0E3A0CD31F8C45C648806FDCC83EC7FFB54093D8A9215084D8F788E727848` | `522298` (`144.00 s` – `148.40 s`, `4.40 s`) | `afade=t=in:st=0:d=0.08,afade=t=out:st=4.32:d=0.08` |
| `environment/frog_01.wav` | `3.20 s` | `153,716 B` | `8367B9230483A5026F032EDD6788BF00117C333AC99718B5BFF2AE1567D4892C` | `802737` (`0.05 s` – `3.25 s`, `3.20 s`) | `afade=t=in:st=0:d=0.04,afade=t=out:st=3.16:d=0.04` |
| `environment/dog_01.wav` | `1.70 s` | `81,848 B` | `742E8EB6198B3DF550F92B3AB5072B48F3C3C1E0640B8FBB7A00551098B367CD` | `737196` (`1.00 s` – `2.70 s`, `1.70 s`) | `afade=t=in:st=0:d=0.05,afade=t=out:st=1.65:d=0.05` |
| `environment/dog_02.wav` | `2.40 s` | `115,448 B` | `0C8CC3AA44693F2DF3A6E8B055CDFE1EDFCD00FDB6C08DE46C3B5DFC93372FB7` | `737196` (`9.90 s` – `12.30 s`, `2.40 s`) | `afade=t=in:st=0:d=0.05,afade=t=out:st=2.35:d=0.05` |
| `environment/dog_03.wav` | `1.75 s` | `84,170 B` | `EDEC96F6DADDB295495B557086864898DC2B48C5F370FC51609C18A764AE7708` | `843416` (`0.00 s` – `1.75 s`, `1.75 s`) | `afade=t=in:st=0:d=0.04,afade=t=out:st=1.71:d=0.04` |
| `environment/dog_04.wav` | `1.40 s` | `67,448 B` | `42B5729172C7D116D18D0FCAF604570819D65736B6560B65C9A486BE32F7FA05` | `737196` (`5.05 s` – `6.45 s`, `1.40 s`) | `afade=t=in:st=0:d=0.05,afade=t=out:st=1.35:d=0.05` |
| `environment/dog_05.wav` | `1.50 s` | `72,248 B` | `592F60518B57D394AC864E46388C4971EC6EFBB6D05E1790E55C7702BC6826BF` | `737196` (`7.85 s` – `9.35 s`, `1.50 s`) | `afade=t=in:st=0:d=0.05,afade=t=out:st=1.45:d=0.05` |
| `environment/dog_06.wav` | `1.30 s` | `62,648 B` | `69AFA4A051986322AE62B65B835DEC2BF0823BE6A9E5E56BF6A7FFCEC896F833` | `737196` (`13.15 s` – `14.45 s`, `1.30 s`) | `afade=t=in:st=0:d=0.05,afade=t=out:st=1.25:d=0.05` |

**Combined processed size**: `3,086,696` bytes (`2.94 MiB`, `22` files: `15` cricket, `6` dog, `1` frog).

## Original Source Recordings

1. **Crickets At Night - Clean sound** (`522298`)
   - **Creator**: `Defelozedd94`
   - **URL**: https://freesound.org/people/Defelozedd94/sounds/522298/
   - **License**: CC0 1.0 Universal (`https://creativecommons.org/publicdomain/zero/1.0/`)
   - **Original File**: `522298__defelozedd94__crickets-at-night-clean-sound.wav` (`48000 Hz`, `2 ch`, `16-bit`, `169.00 s`)
   - **Original SHA-256**: `D1FBAAE90AF7A23AA9CCEDEA87FEC21A3B2BB81E290F17A4C4AAA1FAE9FECE64`

2. **Rural Distant Dog barks** (`737196`)
   - **Creator**: `Sadiquecat`
   - **URL**: https://freesound.org/people/Sadiquecat/sounds/737196/
   - **License**: CC0 1.0 Universal (`https://creativecommons.org/publicdomain/zero/1.0/`)
   - **Original File**: `737196__sadiquecat__rural-distant-dog-barks.wav` (`44100 Hz`, `2 ch`, `16-bit`, `18.99 s`)
   - **Original SHA-256**: `8D612D99E159D93F54CF16AB728D2E044893AA26614865554F57EC16643FDC2C`

3. **Small Frog Croaks** (`802737`)
   - **Creator**: `clif_creates`
   - **URL**: https://freesound.org/people/clif_creates/sounds/802737/
   - **License**: CC0 1.0 Universal (`https://creativecommons.org/publicdomain/zero/1.0/`)
   - **Original File**: `802737__clif_creates__small-frog-croaks.wav` (`96000 Hz`, `1 ch`, `24-bit`, `3.42 s`)
   - **Original SHA-256**: `0AE2DFCFC531BE31F80093D86330789A07D73E56A1E80979A376FE0F3E455D4C`

4. **Dog barking in the distance** (`843416`)
   - **Creator**: `SpinOpel`
   - **URL**: https://freesound.org/people/SpinOpel/sounds/843416/
   - **License**: CC0 1.0 Universal (`https://creativecommons.org/publicdomain/zero/1.0/`)
   - **Original File**: `843416__spinopel__dog-barking-in-the-distance.wav` (`44100 Hz`, `1 ch`, `16-bit`, `1.96 s`)
   - **Original SHA-256**: `5B129B4BDB519210D047CD4624549677960E633AFCDFD34CD8FAF15E96FA5340`

*(Note: `522299__defelozedd94__crickets-at-night-raw-sound.wav`, SHA-256 `949E183E5FD3A03EF590633E7A349C35C401C30BBC9FE41258CB86AA41679295`, CC0 1.0 Universal by `Defelozedd94` at https://freesound.org/people/Defelozedd94/sounds/522299/, was inspected but not needed because the cleaned recording `522298` provided three clean segments.)*

## Traffic Audio Assets (`assets/audio/traffic/`)

Prepared offline using **FFmpeg 8.0** (`-vn -ac 1 -ar 24000 -c:a pcm_s16le`: mono, 24,000 Hz, signed 16-bit PCM WAV) from verified **CC0 1.0 Universal** Freesound recordings by `kyles`. Looping excerpts (`lorry_idle_01`, `lorry_running_01`–`03`) use a `0.15 s` linear seam overlap crossfade (`afade` + `amix` + `concat`) for click-free looping; `lorry_pass_reference.wav` uses `0.15 s` linear edge fades.

| Processed File | Duration | Size | Processed SHA-256 | Source Extraction (`-ss` / `-t`) | Processing |
| --- | --- | --- | --- | --- | --- |
| `traffic/lorry_idle_01.wav` | `6.00 s` | `288,078 B` | `DB6AD3BA259E3C375F9E626F0F1F917C7ADEB5C65EBE03CA45DDBCDA26DE1443` | `637514` (`2.00 s` – `8.15 s`, loop `6.00 s`) | `0.15 s` seam crossfade |
| `traffic/lorry_running_01.wav` | `6.00 s` | `288,078 B` | `DD8FB7D8FA6A790B7090919FD18F1E5B91AC001F1B7A658B3461E1209B10ED81` | `637514` (`9.00 s` – `15.15 s`, loop `6.00 s`) | `0.15 s` seam crossfade |
| `traffic/lorry_running_02.wav` | `4.60 s` | `220,878 B` | `C58A8BA9DC67E2BF84018A5AC0714F4D8C433BE3FE94CACBBCE3E629FFE7DD5A` | `637913` (`6.00 s` – `10.75 s`, loop `4.60 s`) | `0.15 s` seam crossfade |
| `traffic/lorry_running_03.wav` | `4.20 s` | `201,678 B` | `FA40415BCFD4009BDD7C9EBDDC06058EEAD8768EADC3B52623755871735DB0F7` | `637914` (`6.20 s` – `10.55 s`, loop `4.20 s`) | `0.15 s` seam crossfade |
| `traffic/lorry_pass_reference.wav` | `13.50 s` | `648,078 B` | `F040EE093451F0B1697F6150C23698EE844F23D9A387FB3D8818BA88CE275877` | `637503` (`3.00 s` – `16.50 s`, `13.50 s`) | `afade=t=in:st=0:d=0.15,afade=t=out:st=13.35:d=0.15` |

**Combined traffic processed size**: `1,646,790` bytes (`1.571 MiB`).

### Traffic Source Recordings

1. **engine big truck diesel combine steady or idle.flac** (`637514`)
   - **Creator**: `kyles`
   - **URL**: https://freesound.org/people/kyles/sounds/637514/
   - **License**: CC0 1.0 Universal (`https://creativecommons.org/publicdomain/zero/1.0/`)
   - **Original File**: `637514__kyles__engine-big-truck-diesel-combine-steady-or-idle.flac` (`48000 Hz`, `1 ch`, `16-bit`, `19.02 s`)
   - **Original SHA-256**: `A30AC5E6AC5774610DDAE7775C906351D9FB1A2CE8E7B6246C67482B9F4E4C6B`

2. **truck big diesel engine work up a hill sustained rev and pass by1.flac** (`637913`)
   - **Creator**: `kyles`
   - **URL**: https://freesound.org/people/kyles/sounds/637913/
   - **License**: CC0 1.0 Universal (`https://creativecommons.org/publicdomain/zero/1.0/`)
   - **Original File**: `637913__kyles__truck-big-diesel-engine-work-up-a-hill-sustained-rev-and-pass-by1.flac` (`48000 Hz`, `2 ch`, `16-bit`, `28.58 s`)
   - **Original SHA-256**: `25E626924DDF5B4685593977A47B90FCFAEE2C4310F4E0C523212B4FA476484B`

3. **truck big diesel engine work up a hill sustained rev and pass by2.flac** (`637914`)
   - **Creator**: `kyles`
   - **URL**: https://freesound.org/people/kyles/sounds/637914/
   - **License**: CC0 1.0 Universal (`https://creativecommons.org/publicdomain/zero/1.0/`)
   - **Original File**: `637914__kyles__truck-big-diesel-engine-work-up-a-hill-sustained-rev-and-pass-by2.flac` (`48000 Hz`, `1 ch`, `16-bit`, `25.00 s`)
   - **Original SHA-256**: `D21B2F9602B43B08EECD14CEBF9D725BE95C808B9230B17D5AAF40002D26C69D`

4. **dump truck pass close heavy mid frequency diesel engine doppler.flac** (`637503`)
   - **Creator**: `kyles`
   - **URL**: https://freesound.org/people/kyles/sounds/637503/
   - **License**: CC0 1.0 Universal (`https://creativecommons.org/publicdomain/zero/1.0/`)
   - **Original File**: `637503__kyles__dump-truck-pass-close-heavy-mid-frequency-diesel-engine-doppler.flac` (`48000 Hz`, `2 ch`, `16-bit`, `27.00 s`)
   - **Original SHA-256**: `00232555E3D2A80422516B43B6B858845194DF2CFDFADB59F39E53B486D78AB6`
