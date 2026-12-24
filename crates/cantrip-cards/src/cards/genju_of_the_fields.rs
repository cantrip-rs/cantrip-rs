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

/// "Its controller gains that much life" (CR 608.2h, 119.3): the creature's controller as the ability resolves, or as it last existed,
/// not this ability's.
fn its_controller_gains_that_much_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = g.controller(item.object);
    g.gain_life(player, item.matched_damage_amount() as i32);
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
        its_controller_gains_that_much_life,
        "Whenever this creature deals damage, its controller gains that much life.",
    )
    .sums_per_subject()
    .damage_amount()],
    ..oracle::GENJU_OF_THE_FIELDS
};
