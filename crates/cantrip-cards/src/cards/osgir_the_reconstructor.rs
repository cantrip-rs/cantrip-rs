use cantrip_api::*;
use cantrip_mechanics::{effects, mana_value_x, targets, targets::filters};
use cantrip_oracle as oracle;

/// Which part of the second ability's cost exiles the card: the mana is no part, {T} is part 0, the exile part 1.
const EXILED: CostPart = CostPart(1);

/// "Create two tokens that are copies of the exiled card" (CR 707.2, 111.1): the copiable values of the card in exile that the card
/// paid became (CR 400.7), or as it last was there if it has left (CR 608.2h).
fn create_two_tokens_that_are_copies_of_the_exiled_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.history().ability_cost_objects(item.serial, EXILED).find_map(|card| g.obj(card).became);
    let Some(card) = exiled else { return Ok(()) };
    g.create_token_copies_of(g.copiable_values(card), item.controller, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}").and(sacrifice(1, filters::artifact)),
            effects::target_creature_gets::<2, 0>,
            "{1}, Sacrifice an artifact: Target creature you control gets +2/+0 until end of turn.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        ability(
            cost("{X}").and(TAP).and(measured(&mana_value_x::EXILE_FROM_GRAVEYARD, filters::artifact)),
            create_two_tokens_that_are_copies_of_the_exiled_card,
            "{X}, {T}, Exile an artifact card with mana value X from your graveyard: Create two tokens that are copies of the exiled card. Activate only as a sorcery.",
        )
        .sorcery_speed(),
    ],
    ..oracle::OSGIR_THE_RECONSTRUCTOR
};
