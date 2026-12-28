use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "You draw two cards and target opponent discards two cards." (CR 121.1, 701.9a, 608.2c): one sentence, so the draw comes first
/// and the targeted opponent then discards two of their own choosing.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)?;
    effects::target_player_discards::<2>(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], effect), ..oracle::MINDCULLING };
