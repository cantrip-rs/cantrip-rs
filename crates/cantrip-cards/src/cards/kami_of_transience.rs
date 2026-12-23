use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::{EACH_END_STEP, ENCHANTMENT_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "If an enchantment was put into your graveyard from the battlefield this turn" (CR 603.4): asked of the history as the end step
/// begins and again as the ability resolves. An enchantment as it last was on the battlefield (CR 608.2h), a token included, whoever
/// controlled it, that went to this player's graveyard; where it is now does not matter.
fn an_enchantment_was_put_into_your_graveyard_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.history()
        .select(EventQuery::kind(EventMask::ZONE_CHANGE).from(ZoneKind::Battlefield).to(ZoneKind::Graveyard).this_turn())
        .any(|r| {
            matches!(r.event, Event::ZoneChange { old, to, .. }
                if to == Zone::graveyard(asker.controller) && q.state().last_known(old).is_some_and(|l| l.types.has(CardType::Enchantment)))
        })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            ENCHANTMENT_SPELL_YOU_CAST,
            effects::plus_one_counter_on_this,
            "Whenever you cast an enchantment spell, put a +1/+1 counter on this creature.",
        ),
        triggered(
            EACH_END_STEP,
            effects::may_return_this_card_to_hand,
            "At the beginning of each end step, if an enchantment was put into your graveyard from the battlefield this turn, you may return this card from your graveyard to your hand.",
        )
        .functions_in(IN_A_GRAVEYARD)
        .condition(an_enchantment_was_put_into_your_graveyard_this_turn),
    ],
    ..oracle::KAMI_OF_TRANSIENCE
};
