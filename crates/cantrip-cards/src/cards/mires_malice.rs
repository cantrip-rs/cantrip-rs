use cantrip_api::*;
use cantrip_mechanics::{awaken, effects, targets};
use cantrip_oracle as oracle;

/// "Target opponent discards two cards." (CR 701.9b), then awaken 3 (CR 702.113a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_discards::<2>(g, item)?;
    awaken::awaken(g, item, 3)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effect),
    ways: &[awaken::way(mana("{5}{B}"), "Awaken 3\u{2014}{5}{B}")],
    ..oracle::MIRES_MALICE
};
