# Manlibro de uzo de Age-GUI

**Versio 0.3.0**

Age-GUI estas transplatforma labortabla aplikaĵo kiu provizas simplan grafikan interfacon por ĉifri kaj deĉifri dosierojn per la formato **age**, kun aldona subteno por ciferecaj subskriboj Ed25519.

Licenco: GPL-3.0. La plena teksto estas en `assets/LICENSE.md` kaj malfermiĝas el **Helpo → Licenco (GPLv3)**.

---

## 1. Ĝenerala priskribo

Age-GUI ebligas:

- Generi kaj administri ĉefan identecon (ĉifraj ŝlosiloj age + subskribaj ŝlosiloj Ed25519).
- Protekti la identecon per majstra pasvorto (Argon2 + AES-GCM).
- Teni kontaktilibron kun la publikaj ŝlosiloj de aliaj personoj.
- Interŝanĝi publikajn ŝlosilojn per QR-kodoj.
- Ĉifri dosierojn por unu aŭ pluraj ricevantoj.
- Ĉifri per pasvorto (reĝimo `age -p`) kaj produkti ASCII-kirasitan eligon.
- Deĉifri dosierojn adresitajn al la ĉefa identeco aŭ protektitajn per pasvorto.
- Subskribi dosierojn (generas dosieron `.sig`) kaj kontroli subskribojn.
- Nur subskribi (sen ĉifri) kaj serĉi la subskribanton en la kontaktilibro.
- Labori kun plura dosierselektado, treni-kaj-faligi, kaj lastaj dosieroj.
- Trakti tutan dosierujon (rekursia trarigardo, kun filtriloj).
- Montri la progreson de longaj operacioj, dosiero post dosiero, kaj nuligi ilin.
- Ludi agordeblajn sonojn.

La interfaco estas organizita en klare diferencigitaj kadroj: ĉefa identeco, kontaktilibro, ĉifra ricevanto kaj traktota dokumento. Fiksa statostrio ĉe la fundo informas pri la rezulto de ĉiu ago kaj la progreso de la operacioj.

La lingvo de la interfaco ŝanĝiĝas el la aplikaĵa menuo (**Age-GUI → Lingvo**): Español, English aŭ Esperanto. Ankaŭ eblas ŝargi propran JSON-tradukon.

---

## 2. Bazaj nocioj pri age kaj la uzata subskriba tipo

### age

**age** (Actually Good Encryption) estas moderna, simpla kaj sekura dosierĉifra formato kaj ilo. Ĝi uzas publikan ŝlosilan kriptografion bazitan sur X25519. Ĉiu uzanto posedas:

- **Privatan ŝlosilon** (sekretan) konatan nur al li.
- **Publikan ŝlosilon** kiu povas esti libere dividita.

Ĉiu kiu posedas la publikan ŝlosilon povas ĉifri dosieron por tiu uzanto. Nur tiu kiu posedas la respondan privatan ŝlosilon povas deĉifri ĝin.

En Age-GUI la ĉifraj ŝlosiloj estas prezentataj en la norma age-formato (ĉenoj komenciĝantaj per `age1...`). Ankaŭ SSH-publikaj ŝlosiloj estas akceptataj.

### Cifereca subskribo Ed25519

Krom ĉifrado, Age-GUI inkluzivas subtenon por **ciferecaj subskriboj** per la algoritmo **Ed25519**.

Subskribo pruvas ke specifa dosiero estis produktita de la posedanto de certa subskriba privata ŝlosilo, sen malkaŝi tiun ŝlosilon. La ricevanto kontrolas la subskribon uzante la respondan subskriban publikan ŝlosilon.

**Grava:** subskribo kaj ĉifrado estas sendependaj. Dosiero povas esti ĉifrita, subskribita, ambaŭ aŭ neniu. La subskribo estas konservita en helpa dosiero kun la etendo `.sig` apud la subskribita dosiero.

---

## 3. Kadro de la ĉefa identeco (sendinto/ricevanto)

Ĉi tiu kadro administras la proprajn ŝlosilojn de la uzanto.

### Opcioj kaj eblecoj

- **Vidi ŝlosilojn**: permesas alterni inter la ĉifra ŝlosilo kaj la subskriba ŝlosilo, kaj provizore montri aŭ kaŝi la privatan ŝlosilon.
- **Generi ŝlosilojn**: kreas novan paron de age-ŝlosiloj kaj paron de subskribaj ŝlosiloj Ed25519.
- **Importi age-identecon**: ŝargas identecon en la formato de `age-keygen` (`AGE-SECRET-KEY-1…`, komentoj estas ignorataj) aŭ la malnovan formaton de la aplikaĵo. Se apud la identeco estas dosiero `.sign`, ankaŭ la subskribaj ŝlosiloj estas ŝargitaj.
- **Eksporti age-identecon**: konservas la identecon en la formato legata de la age-CLI. Se ekzistas subskribaj ŝlosiloj Ed25519, ili estas skribitaj en apartan dosieron kun la sama nomo kaj etendo `.sign`.
- **Malfermi ĉifritan identecon / Konservi ĉifritan identecon**: administras la dosieron de la identeco protektitan per majstra pasvorto. La pasvorto devas plenumi fortikecajn postulojn (longo, majuskloj, minuskloj, nombroj kaj simboloj).
- **Konservi senatende**: konservas la ĉifritan identecon sen aldona konfirmo.
- **Fermi identecon**: forviŝas la ŝlosilojn el la memoro de la aplikaĵo.
- **Konstrui publikan QR**: generas QR-kodon kun la ĉifra publika ŝlosilo (kaj laŭvole la subskriba) kune kun nomo kaj retpoŝto, por faciligi la interŝanĝon kun aliaj uzantoj.

La identeco estas aŭtomate konservita en la agorda dosierujo de la aplikaĵo. Se ekzistas ĉifrita identeco, la pasvorto estas postulata ĉe starto.

---

## 4. Kadro de la kontaktilibro

La kontaktilibro konservas la datumojn de la personoj kun kiuj oni deziras interŝanĝi ĉifritajn dosierojn.

### Opcioj kaj eblecoj

- **Aldoni kontakton**: enigu nomon, retpoŝton (laŭvole), ĉifran publikan ŝlosilon kaj subskriban publikan ŝlosilon (laŭvole).
- **Redakti / Forigi**: modifas aŭ forigas ekzistantajn kontaktojn.
- **Malfermi libron / Konservi libron**: ŝargas aŭ konservas la liston de kontaktoj kiel JSON-dosieron.
- **Importi / Eksporti libron**: el la menuo Dosiero aŭ la menuo Kontaktoj.
- **Kontakto el QR**: importas kontakton el bildo de QR-kodo (generita de ĉi tiu aŭ alia instanco de Age-GUI).
- **Generi QR**: kreas QR-kodon de la elektita kontakto por dividi ties publikajn ŝlosilojn.

Ĉiu kontakto povas inkluzivi kaj la ĉifran publikan ŝlosilon (deviga por povi sendi al li dosierojn) kaj la subskriban publikan ŝlosilon (necesa por kontroli subskribojn faritajn de tiu persono).

---

## 5. Kadro de la ĉifra ricevanto

Ĉi tiu kadro elektas al kiu estas adresita la dosiero kiu estos ĉifrita.

### Opcioj kaj eblecoj

- **Unuopa ricevanto**: oni elektas kontakton el la libro aŭ algluas ties ŝlosilon. Akceptata estas age-ŝlosilo (`age1…`) aŭ SSH-publika ŝlosilo (`ssh-ed25519` / `ssh-rsa`).
- **Pluraj ricevantoj**: aktivigu la respondan markobutonon kaj elektu plurajn kontaktojn. La rezulta dosiero povos esti deĉifrita de iu ajn el ili.
- **Inkluzivi min**: aŭtomate aldonas la publikan ŝlosilon de la ĉefa identeco al la listo de ricevantoj. Tiel la uzanto mem ankaŭ povos deĉifri la dosieron poste.
- Montrado de la ĉifra publika ŝlosilo kaj, se disponebla, de la subskriba publika ŝlosilo de la elektita ricevanto.

Se neniu valida ricevanto estas elektita, la ĉifra operacio ne komenciĝos. La pasvorta reĝimo ne uzas ricevantojn: kiam oni aktivigas ĝin, la elekto malpleniĝas.

---

## 6. Kadro de la traktota dokumento

Ĉi tiu kadro administras la dosieron aŭ dosierujon sur kiu oni operacios.

### Opcioj kaj eblecoj

- **Elekti**: malfermas la elektodialogon. Oni povas elekti plurajn dosierojn samtempe. Se la dosieruja reĝimo estas aktiva, la dialogo petas dosierujon.
- Treni kaj faligi dosierojn sur la fenestron.
- **Lastaj dosieroj**: rapida aliro al la lastaj uzitaj dosieroj (menuo Dosiero).
- **Dosierujoj**: ŝaltas aŭ malŝaltas la dosierujan reĝimon. La butono estas verda kiam aktiva. Vidu sekcion 7.
- **Ĉifri per pasvorto**: ne uzas la kontaktilibron. Ekvivalentas al `age -p`. Kiam aktivigita, se estis kontakto en la kombokesto ĝi pasas al mana reĝimo; se estis pluraj ricevantoj, la elekto restas je 0. La sama pasvorto servas poste por deĉifri.
- **ASCII-kirasa**: skribas la `.age` kiel tekston, por retpoŝto aŭ por alglui.
- Ĉefaj agbutonoj:
  - **Ĉifri**: ĉifras la elektitajn dosierojn por la elektita(j) ricevanto(j), aŭ per pasvorto se tiu opcio estas aktiva. Generas dosierojn `.age`.
  - **Ĉifri kaj subskribi**: ĉifras kaj subskribas ĉiun rezulton, generante ankaŭ `.sig`.
  - **Deĉifri**: deĉifras ĉiun dosieron `.age` per la ĉefa identeco aŭ, se la dosiero estas pasvorta, per la pasvorto skribita en ĉi tiu kadro.
  - **Nur subskribo**: subskribas la elektitan dosieron sen ĉifri ĝin, generante `.sig`.
  - **Kontroli subskribon**: kontrolas la `.sig` de ĉiu dosiero, per la subskriba ŝlosilo de la ricevanto aŭ la propra.
  - **Serĉi subskribanton**: provas lokalizi en la kontaktilibro la posedanton de la subskriba publika ŝlosilo kiu kongruas kun la `.sig` de la dosiero.

La samaj agoj estas en la menuo **Cifrado**.

Kiam finiĝas ĉifrado, deĉifrado, ĉifrado kun subskribo aŭ nura subskribo, la statostrio montras **Malfermi dosierujon** por iri al la dosierujo de la lasta generita dosiero.

---

## 7. Dosieruja reĝimo

1. Premu **Dosierujoj**. Malfermiĝas la dialogo **Opcioj por ŝargado de dosierujoj** (Eskapo aŭ **Nuligi** malŝaltas la reĝimon).
2. Laŭvole indiku:
   - **etendan filtrilon** (ekzemple `pdf` aŭ `txt`; malplena = ĉiuj dosieroj);
   - **Ekskludi kaŝitajn dosierojn**;
   - **Ekskludi jam ĉifritajn dosierojn (.age)**.
3. Premu **Akcepti** (aŭ Enigon) kaj poste **Elekti** por elekti la dosierujon. Age-GUI trarigardas ĝin rekursie kaj retenas la dosierojn kiuj plenumas la filtrilojn.
4. Se nenio kongruas, la statostrio tion indikas.

**Kien skribiĝas la rezultoj**

- **Ĉifri** kaj **Ĉifri kaj subskribi**: en frata dosierujo nomita `DosierujNomo_age`, apud la elektita dosierujo, konservante la substrukturon. Ĉiu ĉifrita dosiero ricevas la etendon `.age`.
- **Deĉifri**: en ĉi tiu revizio la klara dosiero skribiĝas **apud la fonta `.age`** (kun unika nomo se tiu nomo jam ekzistas), ne ene de `DosierujNomo_age`.

Kiam la dosierujo estas elektita, la statostrio memorigas la nomon de la eliga dosierujo `DosierujNomo_age`. Tiu celo estas uzata dum ĉifrado.

---

## 8. Statostrio, progreso kaj nuligo

La statostrio, situanta ĉe la fundo de la fenestro, ĉiam montras:

- La lastan butonon aŭ agon plenumitan.
- Priskriban mesaĝon de la rezulto de la operacio (sukceso, eraro aŭ aktuala stato).
- **Progresostrion** kun procento dum ĉifrado kaj deĉifrado.
- Butonon **Nuligi** dum operacio rulas. La nuligo estas kunlabora: ĝi haltas inter dosieroj kaj ene de la kopi-bukloj. La fina mesaĝo estas **Operacio nuligita**.
- **Malfermi dosierujon** kiam la lasta ago produktis dosieron (ĉifri, deĉifri, ĉifri kaj subskribi, aŭ nur subskribi).

Se pluraj dosieroj estas traktataj, la procento antaŭeniras dosiero post dosiero kaj la mesaĝo montras kiun oni traktas (`n/total` kaj la nomo).

Ekzemploj de kutimaj mesaĝoj:

- “Ĉifrante...” / “Deĉifrante...” (dum la operacio).
- “OK: vojo/al/la/rezulta/dosiero” (operacio finita sukcese).
- Priskribaj erarmesaĝoj kiam iu validigo malsukcesas (mankas ricevanto, malĝusta ŝlosilo, dosiero ne trovita, ktp.).

---

## 9. Menuoj

La menustrio estas: **Age-GUI**, **Dosiero**, **Identeco**, **Kontaktoj**, **Montri**, **Cifrado** kaj **Helpo**.

### Menuo Age-GUI

- **Pri Age-GUI**: skribas en la statostrio mallongan priskribon kaj la versinumero (ekde 0.3.0 ĝi ne plu estas sub Helpo).
- **Preferoj** (konservitaj kaj restaŭritaj ĉe la sekva malfermo):
  - **Sono-fonto**: *Propraj tonoj (defaŭlte)*, generitaj de la aplikaĵo, aŭ *Sistemaj sonoj*.
  - **Sonoj**: la aktiva reĝimo montriĝas kursive. Opcioj: *Malŝaltitaj*, *Nur eraroj*, *Sukceso kaj eraroj* kaj *Ĉiuj*.
- **Lingvo**: la hispana, Esperanto, la angla, aŭ ŝargi propran JSON.
- **Fermi aplikaĵon**.

### Menuo Helpo

- **Uzantogvidilo**: malfermas ĉi tiun manlibron en la aktiva interfaca lingvo (hispana → `MANUAL_DE_USO.md`, angla → `USER_MANUAL.md`, Esperanto → `MANUALO.md`).
- **Licenco (GPLv3)**: malfermas `LICENSE.md` (en `assets/` aŭ apud la rulebla dosiero).
- **Vidi fontkodon**: malfermas en la retumilo <https://github.com/onematic/Age-GUI>.

---

## Finaj notoj

- Privataj ŝlosiloj neniam estas permanente montrataj en klara teksto kaj estas traktataj kun la taŭgaj antaŭzorgoj en memoro (`secrecy`, `zeroize`).
- Oni rekomendas protekti la ĉefan identecon per majstra pasvorto.
- Konservu sekurajn rezervkopiojn de viaj privataj ŝlosiloj. Sen ili ne estos eble deĉifri dosierojn adresitajn al vi nek generi novajn subskribojn.
- La aplikaĵo estas disponebla en la hispana, la angla kaj Esperanto (**Age-GUI → Lingvo**).
- Age-GUI estas libera programaro sub la licenco GPL-3.0.

---

*Age-GUI — age-ĉifra ilo kun subteno de subskribo*  
*Versio 0.3.0*
