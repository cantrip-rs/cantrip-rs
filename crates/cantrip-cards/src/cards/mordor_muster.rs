use cantrip_api::*;
use cantrip_mechanics::amass::amass_orcs;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "You draw a card and you lose 1 life. Amass Orcs 1." (CR 121.1, 119.3, 701.47a): the draw and the life loss, then the amass.
fn draw_lose_and_amass(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw_a_card_and_lose_1_life(g, item)?;
    amass_orcs::<1>(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_lose_and_amass),
    ..oracle::MORDOR_MUSTER
};
