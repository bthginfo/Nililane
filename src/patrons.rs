//! The people behind the harbor quests: who asks, what they say and the keepsake they
//! give Nili in return. A keepsake helps for as long as Nili works in this harbor.

use serde::{Deserialize, Serialize};

use crate::{
    campaign::{CHAPTERS, Chapter, Goal, Region, harbor_stage},
    model::{Building, Kind, Town},
    quest_mix::{Theme, theme},
    tips::shuffle,
};

pub struct Patron {
    pub name: &'static str,
    pub trade: &'static str,
    /// The picture in `assets/ui`.
    pub portrait: &'static str,
}

const fn patron(name: &'static str, trade: &'static str, portrait: &'static str) -> Patron {
    Patron {
        name,
        trade,
        portrait,
    }
}

/// Six people per region, one for each kind of quest.
static PATRONS: [[Patron; 6]; Region::ALL.len()] = [
    [
        patron("Theron", "Baumeister", "patron_0_0"),
        patron("Kalliope", "Werkmeisterin", "patron_0_1"),
        patron("Melina", "Marktfrau", "patron_0_2"),
        patron("Niko", "Botenkind", "patron_0_3"),
        patron("Oma Eleni", "Gastgeberin", "patron_0_4"),
        patron("Käpt’n Stavros", "Seehändler", "patron_0_5"),
    ],
    [
        patron("Marcus", "Baumeister", "patron_1_0"),
        patron("Livia", "Werkmeisterin", "patron_1_1"),
        patron("Claudia", "Marktfrau", "patron_1_2"),
        patron("Titus", "Botenkind", "patron_1_3"),
        patron("Oma Cornelia", "Gastgeberin", "patron_1_4"),
        patron("Quintus", "Kaufherr", "patron_1_5"),
    ],
    [
        patron("Daichi", "Zimmermeister", "patron_2_0"),
        patron("Hanako", "Werkmeisterin", "patron_2_1"),
        patron("Sakura", "Marktfrau", "patron_2_2"),
        patron("Kenta", "Botenkind", "patron_2_3"),
        patron("Oma Chiyo", "Gastgeberin", "patron_2_4"),
        patron("Meister Haruto", "Kaufmann", "patron_2_5"),
    ],
    [
        patron("Bjarne", "Zimmermann", "patron_3_0"),
        patron("Solveig", "Werkmeisterin", "patron_3_1"),
        patron("Freya", "Marktfrau", "patron_3_2"),
        patron("Leif", "Botenkind", "patron_3_3"),
        patron("Oma Astrid", "Gastgeberin", "patron_3_4"),
        patron("Käpt’n Olaf", "Seehändler", "patron_3_5"),
    ],
    [
        patron("Karim", "Baumeister", "patron_4_0"),
        patron("Yasmin", "Werkmeisterin", "patron_4_1"),
        patron("Laila", "Marktfrau", "patron_4_2"),
        patron("Sami", "Botenkind", "patron_4_3"),
        patron("Oma Amina", "Gastgeberin", "patron_4_4"),
        patron("Harun", "Karawanenführer", "patron_4_5"),
    ],
];

fn seat(theme: Theme) -> usize {
    match theme {
        Theme::Build => 0,
        Theme::Improve => 1,
        Theme::Sell => 2,
        Theme::Nili => 3,
        Theme::Guests => 4,
        Theme::Trade => 5,
    }
}

/// Who asks for this in this harbor.
pub fn of(chapter: usize, goal: Goal) -> &'static Patron {
    &PATRONS[CHAPTERS[chapter].region as usize][seat(theme(goal))]
}

/// Somebody of the region who thanks Nili on an adventure island.
pub fn helper(region: Region, turn: usize) -> &'static Patron {
    &PATRONS[region as usize][turn % 6]
}

/// What the patron says when the quest comes up.
pub fn request(chapter: usize, goal: Goal) -> &'static str {
    let lines: [&str; 3] = match theme(goal) {
        Theme::Build => [
            "Die Pläne liegen bereit. Jetzt fehlt nur noch jemand, der anpackt!",
            "Hier ist noch Platz. Stell dir vor, wie schön das wird!",
            "Ein guter Hafen wächst Haus für Haus. Fangen wir an?",
        ],
        Theme::Improve => [
            "Das läuft schon gut. Aber da geht noch mehr, glaub mir!",
            "Mit ein paar Handgriffen wird daraus ein Schmuckstück.",
            "Die Leute stehen Schlange. Zeit für den Ausbau!",
        ],
        Theme::Sell => [
            "Riechst du das? Alles frisch! Jetzt brauchen wir nur noch Kundschaft.",
            "Die Körbe sind voll. Hilfst du mir, sie leer zu bekommen?",
            "Heute wird verkauft, bis der letzte Gast geht!",
        ],
        Theme::Nili => [
            "Du bist doch schnell zu Fuß, Nili. Ich brauch dich!",
            "Allein schaff ich das nie. Kommst du mit?",
            "Wetten, du bist schneller als ich?",
        ],
        Theme::Guests => [
            "Ein Gast, der lächelt, kommt wieder. So einfach ist das.",
            "Machen wir es ihnen so richtig gemütlich, ja?",
            "Früher war die Gasse voller Lachen. Das kriegen wir wieder hin!",
        ],
        Theme::Trade => [
            "Der Wind steht gut und das Geschäft auch. Bist du dabei?",
            "Aus kleinen Münzen werden große Reisen, mein Freund.",
            "Ich habe schon viele Häfen gesehen. Deiner hat das Zeug zu mehr!",
        ],
    };
    // People say what only somebody from here would say. Greece, where the journey
    // begins, also knows the general lines above.
    let region = CHAPTERS[chapter].region;
    let turn = (chapter + pick(chapter, goal)) % 2;
    match (region, turn) {
        (Region::Greece, 1) => lines[pick(chapter, goal)],
        (Region::Greece, _) | (_, 0) => LOCAL[region as usize][seat(theme(goal))],
        _ => MORE[region as usize - 1][seat(theme(goal))],
    }
}

/// A second line for each person outside Greece.
static MORE: [[&str; 6]; Region::ALL.len() - 1] = [
    [
        "Ziegel, Mörtel, gute Laune: Alles da. Nur du hast noch gefehlt!",
        "Wasser marsch! Mit etwas Feinschliff staunt sogar der Kaiser.",
        "Frische Ware, ehrlicher Preis! Das ruf ich heute, bis ich heiser bin.",
        "Sandalen festziehen, Nili! Wir laufen wie die Boten des Kaisers.",
        "Unter den Arkaden ist noch Platz. Holen wir die Leute aus der Sonne!",
        "Gute Straßen, gute Geschäfte. Wo die einen sind, sind die anderen nicht weit.",
    ],
    [
        "Das Dach zuerst schwungvoll, dann stabil. Oder war es andersherum?",
        "Ein Meister ist nie fertig. Schauen wir, was noch geht!",
        "Alles hübsch gefaltet und gestapelt. Jetzt fehlen nur noch die Käufer.",
        "Pssst, ich kenne einen Weg durch den Bambus. Wer zuerst da ist!",
        "Die Laternen brennen schon. Zeit, dass Gäste kommen!",
        "Ein Boot aus Osaka hat angelegt. Zeigen wir, was wir können!",
    ],
    [
        "Hammer in die Hand, Mütze auf! Vor dem ersten Schnee steht das.",
        "Bei uns hält alles hundert Jahre. Dieses hier soll zweihundert schaffen.",
        "Warm eingepackt und frisch gewebt. Wer friert, der kauft!",
        "Kapuze zu und los! Bis zum Leuchtfeuer und zurück.",
        "Am langen Tisch rücken wir zusammen. Für jeden ist noch Platz.",
        "Hinter dem Horizont wartet Silber. Aber nur auf volle Schiffe!",
    ],
    [
        "Bis der Mond aufgeht, soll der erste Bogen stehen. Schaffen wir das?",
        "Meine Großmutter kannte jede Quelle hier. Ich will sie stolz machen!",
        "Probier mal, das ist Rosenwasser. Damit bleibt jeder am Stand stehen.",
        "Barfuß über die kühlen Fliesen, ich zeig dir die Abkürzung!",
        "Setzt euch, es gibt Minztee! Nur müde Gäste fehlen mir noch.",
        "Die Sterne stehen gut für eine Reise. Haben wir genug geladen?",
    ],
];

/// One line per person that fits nowhere but in their region.
static LOCAL: [[&str; 6]; Region::ALL.len()] = [
    [
        "Weiße Mauern, blaue Tür, mehr braucht ein Haus am Meer nicht. Packst du an?",
        "Mein Großvater hat hier schon gehämmert. Machen wir es noch schöner!",
        "Oliven, Brot und ein Schwatz: So verkauft man in der Ägäis!",
        "Ich kenn jede Abkürzung zwischen den Säulen. Komm mit!",
        "Bei uns geht niemand hungrig vom Hof. Auch du nicht, Nili.",
        "Von Kreta bis Rhodos fragt man schon nach diesem Hafen!",
    ],
    [
        "Bogen für Bogen, so baut Rom. Reichst du mir den nächsten Stein?",
        "Selbst der Senat hat klein angefangen. Bauen wir größer!",
        "Wer auf dem Forum verkauft, braucht eine laute Stimme. Hast du eine?",
        "Alle Wege führen nach Rom, aber ich kenne die schnellsten!",
        "Erst ins Bad, dann an den Tisch. So wird ein Tag gut.",
        "Mein Schiff liegt in Ostia und wartet nur auf Ware.",
    ],
    [
        "Gutes Holz braucht keinen Nagel, nur geduldige Hände.",
        "Jeden Tag ein kleines Stück besser. So machen wir das hier.",
        "Wenn die Kirschen blühen, haben alle Hunger. Schnell, an den Stand!",
        "Ich renne die Tempeltreppe hoch und runter. Schaffst du das auch?",
        "Setz dich, trink einen Tee. Und dann kümmern wir uns um die Gäste.",
        "Reis, Papier und Seide: Drei Dinge öffnen jede Tür.",
    ],
    [
        "Gras aufs Dach und dicke Balken, dann kann der Winter kommen!",
        "Der Sturm prüft jede Fuge. Machen wir sie fester!",
        "Frisch aus dem Rauch! Bei dem Duft kommen sogar die Möwen.",
        "Wer zuerst am Bootshaus ist, bekommt den größten Fisch!",
        "Draußen pfeift der Wind, drinnen brennt das Feuer. Hol sie rein!",
        "Mein Drachenboot ist bereit. Fehlt nur noch die Ladung.",
    ],
    [
        "Dicke Mauern halten die Hitze draußen. Hilfst du mir beim Lehm?",
        "Ein Tropfen Wasser mehr, und der ganze Garten dankt es dir.",
        "Zimt, Safran, Datteln! Heute Nacht riecht die ganze Gasse danach.",
        "Im Mondlicht ist der Sand kühl. Da läuft es sich am besten!",
        "Ein Gast ist ein Geschenk der Wüste. Machen wir ihm Platz.",
        "Meine Kamele kennen den Weg. Du kennst die richtigen Waren.",
    ],
];

/// A cheer in the manner of the region, in front of the patron's thanks.
fn cheer(chapter: usize, goal: Goal) -> &'static str {
    let cheers: [&str; 3] = match Region::of(chapter) {
        Region::Greece => ["Opa!", "Beim Poseidon!", "Kalá!"],
        Region::Rome => ["Bravissimo!", "Beim Jupiter!", "Bene, bene!"],
        Region::Japan => ["Sugoi!", "Arigato, Nili-san!", "Wie schön!"],
        Region::Nordic => ["Beim Thor!", "Skål!", "Potz Möwendreck!"],
        Region::Oasis => ["Yalla!", "Mabruk!", "Bei allen Sternen!"],
    };
    cheers[(pick(chapter, goal) + chapter / 3) % 3]
}

/// What the patron says when the work is done.
pub fn thanks(chapter: usize, goal: Goal) -> String {
    format!("{} {}", cheer(chapter, goal), gratitude(chapter, goal))
}

fn gratitude(chapter: usize, goal: Goal) -> &'static str {
    let region = CHAPTERS[chapter].region as usize;
    if region > 0 {
        return DEBT[region - 1][seat(theme(goal))];
    }
    let lines: [&str; 3] = match theme(goal) {
        Theme::Build => [
            "Steht wie eine Eins! Such dir etwas aus, das hast du dir verdient.",
            "Genau so hatte ich mir das vorgestellt. Danke dir!",
            "Darauf bin ich richtig stolz. Hier, das ist für dich.",
        ],
        Theme::Improve => [
            "Schau dir das an, wie neu! Nimm dir etwas aus meiner Kiste.",
            "Ich hab’s ja gesagt: ein Schmuckstück. Danke, Nili!",
            "Saubere Arbeit! Das ist für dich.",
        ],
        Theme::Sell => [
            "Ausverkauft! Dass ich das noch erlebe. Such dir was aus!",
            "Alle Körbe leer. Du bist ein Schatz, Nili!",
            "So ein Markttag! Hier, ein kleines Dankeschön.",
        ],
        Theme::Nili => [
            "Boah, warst du schnell! Willst du was aus meiner Sammlung?",
            "Wir zwei sind das beste Team der ganzen Gasse!",
            "Das erzähl ich allen! Hier, such dir was aus.",
        ],
        Theme::Guests => [
            "Hörst du das Lachen? Das warst du. Komm, nimm dir etwas.",
            "So viele glückliche Gesichter! Danke, mein Schatz.",
            "Das Herz geht mir auf. Hier, das ist für dich.",
        ],
        Theme::Trade => [
            "Ein glänzendes Geschäft! Du hast einen Wunsch frei.",
            "Mit dir handle ich gern. Greif zu!",
            "Davon werden sie in jedem Hafen erzählen. Such dir was aus!",
        ],
    };
    lines[pick(chapter, goal)]
}

/// How the people outside Greece say thank you.
static DEBT: [[&str; 6]; Region::ALL.len() - 1] = [
    [
        "Das hält tausend Jahre! Such dir etwas aus.",
        "So glatt war der Marmor noch nie. Das ist für dich!",
        "Die Körbe sind leer und mein Beutel ist voll. Greif zu!",
        "Schneller als jeder Wagen im Zirkus! Willst du was davon?",
        "Alle satt und sauber, so muss das sein. Nimm dir etwas, Kind.",
        "Ein Handschlag, ein Wort, ein Geschenk. So macht man das bei uns.",
    ],
    [
        "Kein Balken knarrt. Bitte, nimm ein kleines Geschenk an.",
        "Jetzt ist es schön und ruhig zugleich. Such dir etwas aus.",
        "Nicht ein Krümel ist übrig! Das hier habe ich für dich eingepackt.",
        "Du bist ja leiser als ein Fuchs und schneller! Hier, für dich.",
        "Alle haben gelächelt. Heute Abend trinke ich meinen Tee sehr zufrieden.",
        "Ein guter Handel macht beide froh. Wähle, was dir gefällt.",
    ],
    [
        "Da bläst kein Sturm mehr durch! Nimm dir was aus der Truhe.",
        "Das ist Arbeit, die man noch den Enkeln zeigt. Für dich!",
        "Alles weg, sogar das Regal wollten sie kaufen! Such dir was aus.",
        "Ich krieg kaum noch Luft, so schnell warst du! Hier, nimm.",
        "So laut war es am Feuer lange nicht. Komm, das ist für dich.",
        "Davon singen wir beim nächsten Fest! Greif in die Kiste.",
    ],
    [
        "Schau, wie das Mondlicht darauf fällt. Such dir etwas aus!",
        "Jetzt blüht hier alles. Nimm das als Dank mit auf den Weg.",
        "Sogar die letzte Dattel ist verkauft! Wähl dir etwas Schönes.",
        "Meine Spuren im Sand sind noch warm, so schnell ging das! Für dich.",
        "Volle Kissen, volle Gläser, frohe Gäste. Das hier schenke ich dir.",
        "Die Kamele nicken schon zufrieden. Nimm, was dir gefällt!",
    ],
];

fn pick(chapter: usize, goal: Goal) -> usize {
    let place = CHAPTERS[chapter]
        .objectives(chapter)
        .position(|other| other.label() == goal.label())
        .unwrap_or(0);
    (chapter + place) % 3
}

/// A thank-you gift. Each one can be picked twice in a harbor and then counts double.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Keepsake {
    Trowel,
    Lantern,
    Basket,
    Savings,
    Sandals,
    Shell,
    Wreath,
    Purse,
    Drum,
    Bell,
    Ledger,
}

impl Keepsake {
    pub const ALL: [Self; 11] = [
        Self::Trowel,
        Self::Lantern,
        Self::Basket,
        Self::Savings,
        Self::Sandals,
        Self::Shell,
        Self::Wreath,
        Self::Purse,
        Self::Drum,
        Self::Bell,
        Self::Ledger,
    ];
    const MOST: u32 = 2;

    pub fn name(self) -> &'static str {
        match self {
            Self::Trowel => "Werkzeugkiste",
            Self::Lantern => "Hafenlaterne",
            Self::Basket => "Vorratskorb",
            Self::Savings => "Sparschwein",
            Self::Sandals => "Leichte Sandalen",
            Self::Shell => "Glücksmuschel",
            Self::Wreath => "Ehrenkranz",
            Self::Purse => "Voller Beutel",
            Self::Drum => "Festtrommel",
            Self::Bell => "Alarmglocke",
            Self::Ledger => "Auftragsbuch",
        }
    }

    pub fn effect(self, chapter: usize) -> String {
        match self {
            Self::Trowel => "Bauen und Ausbauen kostet hier 12 % weniger.".to_owned(),
            Self::Lantern => "Jeden Tag kommen zwei Gäste mehr mit der Fähre.".to_owned(),
            Self::Basket => "Jeder Laden hat täglich zwei Portionen mehr.".to_owned(),
            Self::Savings => "Jeden Abend gibt es fünf Münzen extra.".to_owned(),
            Self::Sandals => "Nili läuft in diesem Hafen immer schneller.".to_owned(),
            Self::Shell => "Jedes Trinkgeld aus der Gasse ist eine Münze mehr wert.".to_owned(),
            Self::Wreath => "Jede Tour bringt zusätzlich drei Münzen und ein Ansehen.".to_owned(),
            Self::Purse => format!("Sofort {} Münzen auf die Hand.", purse(chapter)),
            Self::Drum => "Jedes Gassenspiel mit Stern bringt vier Münzen mehr.".to_owned(),
            Self::Bell => "Bei Zwischenfällen hast du zehn Sekunden mehr Zeit.".to_owned(),
            Self::Ledger => "Das Extra für heute bringt sechs Münzen mehr.".to_owned(),
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Trowel => "toolbox",
            Self::Lantern => "lampion",
            Self::Basket => "adventure_food",
            Self::Savings => "savings",
            Self::Sandals => "sandals",
            Self::Shell => "wear_shell",
            Self::Wreath => "wear_laurel",
            Self::Purse => "budget",
            Self::Drum => "play_dance",
            Self::Bell => "temple_bell",
            Self::Ledger => "book",
        }
    }
}

/// A purse pays for about one more shop, however far Nili has travelled.
fn purse(chapter: usize) -> u32 {
    20 + harbor_stage(chapter) as u32
}

/// What a trade costs once the trowels have done their share.
fn reduced(cost: u32, trowels: u32) -> u32 {
    cost - (cost * 12 * trowels + 50) / 100
}

impl Town {
    /// How many of these Nili has been given here.
    pub fn keepsakes(&self, kind: Keepsake) -> u32 {
        self.gifts.iter().filter(|&&gift| gift == kind).count() as u32
    }

    pub fn build_cost(&self, kind: Kind) -> u32 {
        reduced(kind.cost(), self.keepsakes(Keepsake::Trowel))
    }

    pub fn upgrade_cost(&self, building: Building) -> u32 {
        reduced(building.upgrade_cost(), self.keepsakes(Keepsake::Trowel))
    }

    /// The finished quest whose patron still waits to say thank you. They come by in the
    /// morning, when there is time for it.
    pub fn grateful(&self, chapter: &Chapter) -> Option<(usize, Goal)> {
        if !self.planning() || !self.quest_chain {
            return None;
        }
        chapter
            .objectives(self.chapter)
            .enumerate()
            .find(|&(index, goal)| {
                self.thanked & 1 << index.min(63) == 0 && self.goal(goal).0 >= goal.target()
            })
    }

    /// The three gifts to choose from. They stay the same when the game is reloaded.
    /// Something new comes first, a second one of a kind only when nothing else is left.
    pub fn gift_offer(&self) -> [Keepsake; 3] {
        // Every harbor has its own order, and each thank-you goes on where the last ended.
        let mut gifts = Keepsake::ALL;
        shuffle(&mut gifts, self.chapter as u32 * 1_511 + 7);
        gifts.rotate_left(self.thanked.count_ones() as usize * 3 % Keepsake::ALL.len());
        let (fresh, again): (Vec<_>, Vec<_>) = gifts
            .into_iter()
            .filter(|&gift| gift == Keepsake::Purse || self.keepsakes(gift) < Keepsake::MOST)
            .partition(|&gift| self.keepsakes(gift) == 0);
        let choices = [fresh, again].concat();
        std::array::from_fn(|n| choices[n])
    }

    pub fn accept_gift(&mut self, chapter: &Chapter, gift: Keepsake) -> bool {
        let Some((index, _)) = self.grateful(chapter) else {
            return false;
        };
        if !self.gift_offer().contains(&gift) {
            return false;
        }
        self.thanked |= 1 << index.min(63);
        if gift == Keepsake::Purse {
            self.coins += purse(self.chapter);
        } else {
            self.gifts.push(gift);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_quest_has_a_patron_with_words_and_a_picture() {
        for (index, chapter) in CHAPTERS.iter().enumerate() {
            for goal in chapter.objectives(index) {
                let patron = of(index, goal);
                assert!(patron.portrait.starts_with("patron_"));
                assert!(request(index, goal).chars().count() < 90);
                assert!(thanks(index, goal).chars().count() < 100);
            }
        }
    }

    #[test]
    fn nobody_repeats_what_was_said_in_another_region() {
        let mut said = std::collections::HashMap::new();
        for (index, chapter) in CHAPTERS.iter().enumerate() {
            for goal in chapter.objectives(index) {
                for words in [request(index, goal), gratitude(index, goal)] {
                    let region = *said.entry(words).or_insert(chapter.region);
                    assert_eq!(region, chapter.region, "{words}");
                }
            }
        }
    }

    #[test]
    fn a_finished_quest_is_thanked_for_once_with_a_choice_of_gifts() {
        let chapter = &CHAPTERS[0];
        let mut town = Town::new(0, chapter);
        assert!(town.grateful(chapter).is_none());
        assert!(!town.accept_gift(chapter, Keepsake::Purse));
        for goal in chapter.objectives(0) {
            if let Goal::Build(kind, _) = goal {
                town.coins = 200;
                let lot = chapter
                    .layout
                    .lots()
                    .find(|&lot| town.lots[lot].is_none())
                    .unwrap();
                assert!(town.build(chapter, lot, kind));
            }
        }
        let done = town.quests(chapter);
        let Some((index, _)) = town.grateful(chapter) else {
            // The first harbor may not start with a building quest.
            assert!(
                done.iter()
                    .all(|(_, state)| *state != crate::model::QuestState::Done)
            );
            return;
        };
        let offer = town.gift_offer();
        assert!(offer[0] != offer[1] && offer[1] != offer[2] && offer[0] != offer[2]);
        assert!(town.accept_gift(chapter, offer[0]));
        assert!(town.grateful(chapter).is_none_or(|(next, _)| next != index));
        let saved = serde_json::to_string(&town).unwrap();
        let loaded: Town = serde_json::from_str(&saved).unwrap();
        assert_eq!(loaded.gifts, town.gifts);
        assert_eq!(loaded.thanked, town.thanked);
    }

    #[test]
    fn gifts_really_help() {
        let index = 30;
        let chapter = &CHAPTERS[index];
        let plain = Town::new(index, chapter);
        let mut town = plain.clone();
        town.gifts = vec![
            Keepsake::Trowel,
            Keepsake::Trowel,
            Keepsake::Lantern,
            Keepsake::Basket,
        ];
        let kind = chapter.allowed()[0];
        assert!(town.build_cost(kind) < kind.cost());
        assert_eq!(town.visitors(chapter).1, plain.visitors(chapter).1 + 2);
        let (rich, poor) = (town.production(chapter), plain.production(chapter));
        for (lot, building) in town.lots.iter().enumerate() {
            let sells = building.is_some_and(|b| b.kind.service().is_some());
            let more = u16::from(sells && poor.stock[lot] > 0) * 2;
            assert_eq!(rich.stock[lot], poor.stock[lot] + more);
        }
        // As long as there is something new, nobody offers a second one of a kind.
        for gift in town.gift_offer() {
            assert_eq!(town.keepsakes(gift), 0);
        }
        // Two of a kind are the most Nili can get.
        assert!(!town.gift_offer().contains(&Keepsake::Trowel));
    }
}
