use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::statics::has_delayed_ability;
use cantrip_mechanics::{cards_in_hand, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, if you have ten or more cards in hand, it gets +10/+10 until end of turn." (CR 603.4): the
/// intervening "if" is read as the trigger is put on the stack and again as it resolves. "You" is the creature's controller, the
/// one who has the granted ability (CR 109.5, 113.8), not the Aura's.
fn ten_or_more_cards_in_hand(q: &dyn Query, asker: &Asker) -> bool {
    cards_in_hand(q, asker.controller) >= 10
}

/// "Enchanted creature has '...' and '...'" (CR 613.1f): one effect in layer 6 gives both abilities.
fn has_the_hand_size_and_attack_abilities(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    has_delayed_ability::<0>(view, source, chars);
    has_delayed_ability::<1>(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| effects::draw(g, item, 2),
        "When this Aura enters, draw two cards.",
    )],
    delayed: &[
        granted_play_rule(PlayRule::MaximumHandSize(None), "You have no maximum hand size."),
        triggered(triggers::THIS_ATTACKS, |g, item| effects::this_gets::<10, 10>(g, item), "Whenever this creature attacks, if you have ten or more cards in hand, it gets +10/+10 until end of turn.")
            .condition(ten_or_more_cards_in_hand),
    ],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        has_the_hand_size_and_attack_abilities,
        "Enchanted creature has \"You have no maximum hand size\" and \"Whenever this creature attacks, if you have ten or more cards in hand, it gets +10/+10 until end of turn.\"",
    )],
    ..oracle::NERD_RAGE
};
