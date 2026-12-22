use cantrip_api::*;
use cantrip_mechanics::{effects, mana, tokens};
use cantrip_oracle as oracle;
use super::undercity::CARD as UNDERCITY;

/// "You take the initiative, gain 3 life, draw a card, and create a Treasure token": in that order (CR 608.2c).
fn take_the_initiative_gain_three_draw_and_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::take_the_initiative(g, item)?;
    effects::gain_life_amount::<3>(g, item)?;
    effects::draw(g, item, 1)?;
    tokens::create_a_treasure(g, item)
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[ability(
        cost("{2}, {T}").and(SACRIFICE_THIS),
        take_the_initiative_gain_three_draw_and_treasure,
        "{2}, {T}, Sacrifice this artifact: You take the initiative, gain 3 life, draw a card, and create a Treasure token. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    ..oracle::DUNGEONEERS_PACK
};

/// The Undercity is the dungeon the initiative ventures into; listing it here puts it in the card table of a build made of
/// few cards (see `shared_definitions` in tools/maintenance/card-mutate.py).
pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE, &UNDERCITY];
