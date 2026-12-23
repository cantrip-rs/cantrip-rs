use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "{2}: Enchanted Island becomes a 3/2 blue Spirit creature with flying until end of turn. It's still a land." (CR 611.2a).
fn becomes_a_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::enchanted_land_becomes_creature_until_end_of_turn(g, item, (3, 2), Some(ColorSet::of(Color::Blue)), Subtype::Spirit, Keywords::of(&[Keyword::Flying]), None);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Island) }>)),
    abilities: &[
        ability(cost("{2}"), becomes_a_spirit, "{2}: Enchanted Island becomes a 3/2 blue Spirit creature with flying until end of turn. It's still a land."),
        triggered(
            triggers::ATTACHED_PERMANENT_PUT_INTO_GRAVEYARD,
            effects::may_return_this_card_from_graveyard_to_hand,
            "When enchanted Island is put into a graveyard, you may return this card from your graveyard to your hand.",
        ),
    ],
    ..oracle::GENJU_OF_THE_FALLS
};
