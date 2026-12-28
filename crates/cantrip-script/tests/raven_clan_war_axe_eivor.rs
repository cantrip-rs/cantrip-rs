//! Raven Clan War-Axe: "When this Equipment enters, you may search your library and/or graveyard for a card named Eivor, Battle-Ready,
//! reveal it, and put it into your hand. If you search your library this way, shuffle." Eivor is not in the engine yet, so a test-only
//! card has the name (`cantrip_script::run_on`). The scenarios of the card cover the searches that find nothing.

use std::sync::OnceLock;

use cantrip_engine::*;
use cantrip_script::{GameScript, run_on};

static EIVOR: CardDef = CardDef {
    name: "Eivor, Battle-Ready",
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
        let real = cantrip_cards::all().into_iter().filter(|c| c.name != EIVOR.name);
        CardTable::new(real.chain([&EIVOR]))
    })
}

/// Bot1 accepts the "may" and searches both zones: a card of another name is refused, Eivor is revealed and goes to the hand, and
/// the library is shuffled.
#[test]
fn the_war_axe_finds_eivor_in_the_library() {
    let text = "
[Shuffles]
Reverse

[Bot1 Deck]
Black Lotus
Mox Pearl
Raven Clan War-Axe
Swamp x4
Island
Eivor, Battle-Ready
Island
Forest

[Bot2 Deck]
Plains x20

[Actions]
Bot1.Hand.Black Lotus.Cast
Bot1.Pass
Bot2.Pass
Bot1.Hand.Mox Pearl.Cast
Bot1.Pass
Bot2.Pass
Bot1.Battlefield.Black Lotus.Activate(Color: Red)
Bot1.Battlefield.Mox Pearl.Activate
Bot1.Hand.Raven Clan War-Axe.Cast
Bot1.Pass
Bot2.Pass
Bot1.Pass
Bot2.Pass
Bot1.Accept
Bot1.Accept
! Bot1.Search(Island)
Bot1.Search(Eivor, Battle-Ready)

[Expect]
Bot1.Hand = Eivor, Battle-Ready; Swamp; Swamp; Swamp; Swamp
Bot1.Revealed = Eivor, Battle-Ready
Bot1.Shuffles = 1
Bot1.Library = Forest; Island; Island
";
    let script = GameScript::parse(text, "eivor").unwrap_or_else(|e| panic!("eivor: {e}"));
    if let Err(failure) = run_on(&script, table()) {
        panic!("{}", failure.report);
    }
}
