use cantrip_api::*;
use cantrip_mechanics::{effects, targets, targets::filters};
use cantrip_oracle as oracle;

/// "Whenever one or more noncreature permanents are returned to hand" (CR 603.10a): a permanent, of any player, that was no
/// creature as it last existed on the battlefield and went from there to a hand. A card returned from another zone is not one
/// (the ruling 2022-02-18); a token too, which is in the hand for a moment (CR 111.7).
fn noncreature_permanent_returned_to_hand(q: &dyn Query, _source: ObjectId, event: &Event) -> Option<Fired> {
    match *event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Hand) && !q.chars(old).is(CardType::Creature) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Draw a card."
fn draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)
}

/// "Target artifact or enchantment card with mana value X or less from your graveyard" (CR 107.3a, 115.1): X is the one
/// announced for this activation, judged again as it resolves (CR 608.2b).
fn artifact_or_enchantment_card_with_mana_value_x_or_less(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Artifact, CardType::Enchantment])
        && matches!(t, Target::Object(id) if targets::mana_value_is_x_or_less(q, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::ZONE_CHANGE, noncreature_permanent_returned_to_hand),
            draw,
            "Whenever one or more noncreature permanents are returned to hand, draw a card. This ability triggers only once each turn.",
        )
        .triggers_each_turn(1)
        .once_per_batch(),
        ability(
            cost("{X}{W}").and(return_to_hand(1, filters::land)),
            effects::return_first_target_to_battlefield,
            "{X}{W}, Return a land you control to its owner's hand: Return target artifact or enchantment card with mana value X or less from your graveyard to the battlefield. Activate only as a sorcery.",
        )
        .sorcery_speed()
        .targets(&[target(artifact_or_enchantment_card_with_mana_value_x_or_less)])
        .targets_after_x(),
    ],
    ..oracle::TAMESHI_REALITY_ARCHITECT
};
