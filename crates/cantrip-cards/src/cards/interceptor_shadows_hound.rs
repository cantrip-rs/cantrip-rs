use cantrip_api::*;
use cantrip_mechanics::statics::{have_menace, your_of_subtype};
use cantrip_mechanics::{hand, lands};
use cantrip_oracle as oracle;

static RETURN: Question = Question::new(
    "ReturnToBattlefield",
    "pay {cost} to return {subject} from your graveyard to the battlefield tapped and attacking?",
    "",
    "Pay {cost}",
    "Leave it",
);

/// "Whenever you attack with one or more legendary creatures" (CR 508.1m, 603.2c): one of the creatures its controller declares
/// as an attacker is legendary; `once_per_batch` makes the declaration one trigger.
fn a_legendary_creature_you_control_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.controller(*attacker) == me.controller && q.chars(*attacker).supertypes.legendary => Fired::PLAIN,
        _ => None,
    }
}

/// "You may pay {2}{B}. If you do, return this card from your graveyard to the battlefield tapped and attacking." (CR 118.12,
/// 508.4): paid as it resolves, only while the card is the one that triggered (CR 400.7); it attacks what its controller
/// chooses (the ruling, 2025-06-06) and was never declared an attacker.
fn pay_to_return_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if is_live(g, item.object) && g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}{B}"), &RETURN)? {
        hand::put_tapped_and_attacking(g, item.object, item.controller, item.object)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, your_of_subtype::<{ lands::sub(Subtype::Assassin) }>, have_menace, "Assassins you control have menace.")],
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, a_legendary_creature_you_control_attacks),
        pay_to_return_attacking,
        "Whenever you attack with one or more legendary creatures, you may pay {2}{B}. If you do, return this card from your graveyard to the battlefield tapped and attacking.",
    )
    .once_per_batch()
    // It returns this card from the graveyard, so it functions only there (CR 113.6m).
    .functions_in(IN_A_GRAVEYARD)],
    ..oracle::INTERCEPTOR_SHADOWS_HOUND
};
