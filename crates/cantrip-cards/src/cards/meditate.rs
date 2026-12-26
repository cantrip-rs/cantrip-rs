use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Draw four cards. You skip your next turn" (CR 121.1, 614.10).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 4)?;
    effects::you_skip_your_next_turns::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::MEDITATE
};
