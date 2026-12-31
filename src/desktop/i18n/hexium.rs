//! Hexium's own French, Portuguese and Russian strings, kept beside the main
//! tables (as upstream keeps its per-feature ones) so those stay under the
//! source cap.

#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[
    ("TinyASR", "TinyASR"),
    ("Add small offline speech packs for 12 Indian languages and more to the model list", "Ajouter à la liste des modèles de petits packs vocaux hors ligne pour 12 langues indiennes et d’autres langues"),
    ("Small language pack for offline dictation on the CPU", "Petit pack de langue pour dicter hors ligne sur le processeur"),
    ("{model} needs Labs › TinyASR, so Hex uses {fallback} until you turn it on or choose another model", "{model} nécessite Labs › TinyASR, Hex utilise donc {fallback} jusqu'à ce que vous l'activiez ou choisissiez un autre modèle"),
    ("27 Indian languages, with English mixed in as you speak it", "27 langues indiennes, avec l'anglais mêlé comme vous le parlez"),
    ("Learn from your fixes", "Apprendre de vos corrections"),
    ("Correct a misheard word once and Hexium spells it your way from then on", "Corrigez une fois un mot mal entendu et Hexium l'écrira ainsi ensuite"),
    ("Added to Vocabulary", "Ajouté au vocabulaire"),
    ("{term} instead of {heard}", "{term} au lieu de {heard}"),
    ("Remove repeated words", "Supprimer les mots répétés"),
    ("Write a word or phrase you repeated, such as \"about to about to\", once, without an AI model", "Écrit une seule fois un mot ou une expression que vous avez répété, comme \"about to about to\", sans modèle d'IA"),
    ("Quote what's on screen", "Citer ce qui est à l'écran"),
    ("Say a heading or label from the open window and it's quoted as written", "Dites un titre ou un libellé de la fenêtre ouverte et il est cité tel quel"),
    ("Edit each mode's apps and corrections in a Modes pane", "Modifiez les apps et les corrections de chaque mode dans un panneau Modes"),
];

#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("TinyASR", "TinyASR"),
    ("Add small offline speech packs for 12 Indian languages and more to the model list", "Adicione à lista de modelos pequenos pacotes de voz offline para 12 idiomas indianos e outros idiomas"),
    ("Small language pack for offline dictation on the CPU", "Pacote de idioma pequeno para ditar offline na CPU"),
    ("{model} needs Labs › TinyASR, so Hex uses {fallback} until you turn it on or choose another model", "{model} precisa de Labs › TinyASR, então o Hex usa {fallback} até você ativá-lo ou escolher outro modelo"),
    ("27 Indian languages, with English mixed in as you speak it", "27 idiomas indianos, com inglês misturado do jeito que você fala"),
    ("Learn from your fixes", "Aprender com suas correções"),
    ("Correct a misheard word once and Hexium spells it your way from then on", "Corrija uma vez uma palavra mal ouvida e o Hexium passa a escrevê-la assim"),
    ("Added to Vocabulary", "Adicionado ao vocabulário"),
    ("{term} instead of {heard}", "{term} em vez de {heard}"),
    ("Remove repeated words", "Remover palavras repetidas"),
    ("Write a word or phrase you repeated, such as \"about to about to\", once, without an AI model", "Escreve uma única vez uma palavra ou frase que você repetiu, como \"about to about to\", sem um modelo de IA"),
    ("Quote what's on screen", "Citar o que está na tela"),
    ("Say a heading or label from the open window and it's quoted as written", "Diga um título ou rótulo da janela aberta e ele é citado como está escrito"),
    ("Edit each mode's apps and corrections in a Modes pane", "Edite os apps e as correções de cada modo em um painel Modos"),
];

#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("TinyASR", "TinyASR"),
    ("Add small offline speech packs for 12 Indian languages and more to the model list", "Добавить в список моделей небольшие офлайн-пакеты для 12 индийских и других языков"),
    ("Small language pack for offline dictation on the CPU", "Небольшой языковой пакет для диктовки на процессоре без интернета"),
    ("{model} needs Labs › TinyASR, so Hex uses {fallback} until you turn it on or choose another model", "{model} требует Лаборатория › TinyASR, поэтому Hex использует {fallback}, пока вы её не включите или не выберете другую модель"),
    ("Edit each mode's apps and corrections in a Modes pane", "Изменяйте приложения и исправления каждого режима на панели «Режимы»"),
    ("27 Indian languages, with English mixed in as you speak it", "27 индийских языков, с английским вперемешку, как вы говорите"),
    ("Learn from your fixes", "Учиться на ваших исправлениях"),
    ("Correct a misheard word once and Hexium spells it your way from then on", "Исправьте неверно услышанное слово один раз, и Hexium будет писать его так"),
    ("Added to Vocabulary", "Добавлено в словарь"),
    ("{term} instead of {heard}", "{term} вместо {heard}"),
    ("Remove repeated words", "Убирать повторённые слова"),
    ("Write a word or phrase you repeated, such as \"about to about to\", once, without an AI model", "Слово или фразу, которые вы повторили, например \"about to about to\", пишет один раз, без модели ИИ"),
    ("Quote what's on screen", "Цитировать то, что на экране"),
    ("Say a heading or label from the open window and it's quoted as written", "Произнесите заголовок или подпись из открытого окна, и они будут процитированы как есть"),
];
