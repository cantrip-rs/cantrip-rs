use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "{2}: Until end of turn, enchanted Plains becomes a 2/5 white Spirit creature with "Whenever this creature deals damage,
/// its controller gains that much life." It's still a land." (CR 611.2a). The granted trigger is the Aura's delayed ability 0.
fn becomes_a_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::enchanted_land_becomes_creature_until_end_of_turn(
        g,
        item,
        (2, 5),
        Some(ColorSet::of(Color::White)),
        Subtype::Spirit,
        Keywords::of(&[]),
        Some(AbilityRef::delayed(item.ability.card, 0)),
    );
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Plains) }>)),
    abilities: &[
        ability(cost("{2}"), becomes_a_spirit, "{2}: Until end of turn, enchanted Plains becomes a 2/5 white Spirit creature with \"Whenever this creature deals damage, its controller gains that much life.\" It's still a land."),
        triggered(
            triggers::ATTACHED_PERMANENT_PUT_INTO_GRAVEYARD,
            effects::may_return_this_card_from_graveyard_to_hand,
            "When enchanted Plains is put into a graveyard, you may return this card from your graveyard to your hand.",
        ),
    ],
    delayed: &[triggered(
        when(EventMask::DAMAGE, triggers::this_deals_damage),
        effects::gain_matched_damage_life,
        "Whenever this creature deals damage, its controller gains that much life.",
    )
    .sums_per_subject()
    .damage_amount()],
    ..oracle::GENJU_OF_THE_FIELDS
};
