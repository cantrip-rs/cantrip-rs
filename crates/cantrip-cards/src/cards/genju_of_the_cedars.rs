use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "{2}: Enchanted Forest becomes a 4/4 green Spirit creature until end of turn. It's still a land." (CR 611.2a, 613.1d).
fn becomes_a_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::enchanted_land_becomes_creature_until_end_of_turn(g, item, (4, 4), Some(ColorSet::of(Color::Green)), Subtype::Spirit, Keywords::of(&[]), None);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Forest) }>)),
    abilities: &[
        ability(cost("{2}"), becomes_a_spirit, "{2}: Enchanted Forest becomes a 4/4 green Spirit creature until end of turn. It's still a land."),
        triggered(
            triggers::ATTACHED_PERMANENT_PUT_INTO_GRAVEYARD,
            effects::may_return_this_card_from_graveyard_to_hand,
            "When enchanted Forest is put into a graveyard, you may return this card from your graveyard to your hand.",
        ),
    ],
    ..oracle::GENJU_OF_THE_CEDARS
};
