use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "{2}: Until end of turn, enchanted Swamp becomes a 2/2 black Spirit creature with "{B}: This creature gets +1/+1 until end
/// of turn." It's still a land." (CR 611.2a). The granted pump is the Aura's delayed ability at index 0.
fn becomes_a_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::enchanted_land_becomes_creature_until_end_of_turn(
        g,
        item,
        (2, 2),
        Some(ColorSet::of(Color::Black)),
        Subtype::Spirit,
        Keywords::of(&[]),
        Some(AbilityRef::delayed(item.ability.card, 0)),
    );
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Swamp) }>)),
    abilities: &[
        ability(cost("{2}"), becomes_a_spirit, "{2}: Until end of turn, enchanted Swamp becomes a 2/2 black Spirit creature with \"{B}: This creature gets +1/+1 until end of turn.\" It's still a land."),
        triggered(
            triggers::ATTACHED_PERMANENT_PUT_INTO_GRAVEYARD,
            effects::may_return_this_card_from_graveyard_to_hand,
            "When enchanted Swamp is put into a graveyard, you may return this card from your graveyard to your hand.",
        ),
    ],
    delayed: &[ability(cost("{B}"), effects::this_gets::<1, 1>, "{B}: This creature gets +1/+1 until end of turn.")],
    ..oracle::GENJU_OF_THE_FENS
};
