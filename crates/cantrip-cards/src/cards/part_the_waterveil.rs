use cantrip_api::*;
use cantrip_mechanics::{awaken, effects};
use cantrip_oracle as oracle;

/// "Take an extra turn after this one. Exile Part the Waterveil." (CR 500.7, 608.2n), then awaken 6 (CR 702.113a): the spell goes on
/// resolving from exile, so the land is still awakened.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::take_an_extra_turn_and_exile_this(g, item)?;
    awaken::awaken(g, item, 6)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ways: &[awaken::way(mana("{6}{U}{U}{U}"), "Awaken 6\u{2014}{6}{U}{U}{U}")],
    ..oracle::PART_THE_WATERVEIL
};
