use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "The first card you foretell each turn costs {0} to foretell" (CR 702.143a, 118.7a): foretelling a card costs {2}, which this
/// takes off while its controller has foretold no card this turn, before Ranar was there included.
fn first_foretell_costs_nothing(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::SpecialAction(_, ability) = costed else { return CostDelta::NONE };
    let first = || q.history().select(EventQuery::kind(EventMask::FORETOLD).this_turn()).all(|r| r.event.player() != Some(player));
    if player == q.controller(source) && q.activated_ability(ability).is_some_and(|d| d.foretell) && first() {
        CostDelta::less(2)
    } else {
        CostDelta::NONE
    }
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[first_foretell_costs_nothing],
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, triggers::cards_from_your_hand_or_permanents_by_you_exiled),
        tokens::create_a_white_flying_spirit,
        "Whenever one or more cards are put into exile from your hand or a spell or ability you control exiles one or more permanents from the battlefield, create a 1/1 white Spirit creature token with flying.",
    )
    .once_per_batch()],
    ..oracle::RANAR_THE_EVER_WATCHFUL
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
