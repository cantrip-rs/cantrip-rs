use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, tokens};
use cantrip_oracle as oracle;

/// "Draw three cards and create a 0/1 colorless Eldrazi Spawn creature token with "Sacrifice this token: Add {C}."" (CR 121.1,
/// 111.1): the draw first, then one Spawn under the caster's control.
fn draw_three_then_create_an_eldrazi_spawn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 3)?;
    tokens::create_an_eldrazi_spawn(g, item)
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[], draw_three_then_create_an_eldrazi_spawn),
    ..oracle::UNFATHOMABLE_TRUTHS
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
