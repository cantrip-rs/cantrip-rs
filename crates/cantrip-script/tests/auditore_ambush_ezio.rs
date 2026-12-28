//! Auditore Ambush's second mode: "Target player searches their library and/or graveyard for a card named Ezio, Blade of Vengeance,
//! reveals it, and puts it into their hand. If they search their library this way, they shuffle." Ezio is not in the engine yet, so
//! a test-only card has the name (`cantrip_script::run_on`). The scenarios of the card cover the searches that find nothing.

use std::sync::OnceLock;

use cantrip_engine::*;
use cantrip_script::{GameScript, run_on};

static EZIO: CardDef = CardDef {
    name: "Ezio, Blade of Vengeance",
    oracle: true,
    has_cost: true,
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(5),
    toughness: Some(5),
    ..CardDef::BLANK
};

fn table() -> &'static CardTable {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        let real = cantrip_cards::all().into_iter().filter(|c| c.name != EZIO.name);
        CardTable::new(real.chain([&EZIO]))
    })
}

fn play(name: &str, text: &str) {
    let script = GameScript::parse(text, name).unwrap_or_else(|e| panic!("{name}: {e}"));
    if let Err(failure) = run_on(&script, table()) {
        panic!("{name}:\n{}", failure.report);
    }
}

/// Bot1 casts the Ambush with both modes, at Bot2's Memnite and at Bot2: Bot2 answers for the search of their own library, may not
/// take a card of another name, and has Ezio in hand after it. Bot2's library is shuffled, Bot1's is not.
#[test]
fn the_target_player_finds_ezio_in_their_own_library() {
    play(
        "library",
        "
[Shuffles]
Reverse

[Bot1 Deck]
Black Lotus
Mox Jet
Auditore Ambush
Swamp x5
Ezio, Blade of Vengeance
Swamp x12

[Bot2 Deck]
Memnite
Plains x7
Island
Ezio, Blade of Vengeance
Plains x3
Forest

[Actions]
Bot1.Hand.Black Lotus.Cast
Bot1.Pass
Bot2.Pass
Bot1.Hand.Mox Jet.Cast
Bot1.Pass
Bot2.Pass
[T2 Bot2.Main1]
Bot2.Hand.Memnite.Cast
Bot2.Pass
Bot1.Pass
[T3 Bot1.Main1]
Bot1.Battlefield.Black Lotus.Activate(Color: Blue)
Bot1.Battlefield.Mox Jet.Activate
Bot1.Hand.Auditore Ambush.Cast
Bot1.Modes(1; 2)
Bot1.Target(Bot2.Battlefield.Memnite)
Bot1.Target(Bot2)
Bot1.Pass
Bot2.Pass
Bot2.Accept
! Bot2.Search(Island)
Bot2.Search(Ezio, Blade of Vengeance)
? Bot2.Hand = Ezio, Blade of Vengeance; Memnite; Plains; Plains; Plains; Plains; Plains; Plains; Plains
? Bot2.Revealed = Ezio, Blade of Vengeance
? Bot2.Shuffles = 1
? Bot2.Library.Count = 5
? Bot2.Library.Top = Forest

[Expect]
Bot1.Shuffles = 0
Bot1.Revealed = (absent)
Bot1.Hand.Count = 5
",
    );
}

/// Bot2 has discarded Ezio to Lion's Eye Diamond and searches only the graveyard: Ezio is found in Bot2's graveyard, not in Bot1's,
/// the Island there is refused, and no library is shuffled.
#[test]
fn the_target_player_finds_ezio_in_their_own_graveyard() {
    play(
        "graveyard",
        "
[Shuffles]
Reverse

[Bot1 Deck]
Black Lotus
Mox Jet
Auditore Ambush
Swamp x17

[Bot2 Deck]
Lion's Eye Diamond
Ezio, Blade of Vengeance
Island
Plains x17

[Actions]
Bot1.Hand.Black Lotus.Cast
Bot1.Pass
Bot2.Pass
Bot1.Hand.Mox Jet.Cast
Bot1.Pass
Bot2.Pass
[T2 Bot2.Main1]
Bot2.Hand.Lion's Eye Diamond.Cast
Bot2.Pass
Bot1.Pass
Bot2.Battlefield.Lion's Eye Diamond.Activate(Color: Red)
[T3 Bot1.Main1]
Bot1.Battlefield.Black Lotus.Activate(Color: Blue)
Bot1.Battlefield.Mox Jet.Activate
Bot1.Hand.Auditore Ambush.Cast
Bot1.Modes(2)
Bot1.Target(Bot2)
Bot1.Pass
Bot2.Pass
Bot2.Decline
! Bot2.Choose(Island)
Bot2.Choose(Ezio, Blade of Vengeance)

[Expect]
Bot2.Hand = Ezio, Blade of Vengeance
Bot2.Revealed = Ezio, Blade of Vengeance
Bot2.Shuffles = 0
Bot1.Shuffles = 0
Bot1.Revealed = (absent)
",
    );
}
