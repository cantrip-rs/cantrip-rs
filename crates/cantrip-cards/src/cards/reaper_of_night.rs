use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, effects, targets};
use cantrip_oracle as oracle;

/// "Target opponent discards two cards." (CR 701.9): which two is that player's own choice.
pub static HARVEST_FEAR: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effects::target_player_discards::<2>),
    ..oracle::HARVEST_FEAR
};

/// "Whenever this creature attacks, if defending player has two or fewer cards in hand" (CR 508.3a, 603.4): counted as the ability
/// triggers, and the defending player is kept so that the same hand is counted again as it resolves. Attacking a planeswalker, the
/// defending player is that planeswalker's controller.
fn attacks_a_player_with_two_or_fewer_cards(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defending, .. } if *attacker == source && cards_in_hand(q, *defending) <= 2 => {
            Fired::about(Target::Player(*defending))
        }
        _ => None,
    }
}

/// "It gains flying until end of turn.": only if the defending player still has two or fewer cards in hand (CR 603.4). Once it has
/// the keyword, what that player holds no longer matters.
fn gains_flying_if_the_hand_is_still_small(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match item.subject {
        Target::Player(defending) if cards_in_hand(g, defending) <= 2 => effects::this_gains_flying(g, item),
        _ => Ok(()),
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ATTACKS, attacks_a_player_with_two_or_fewer_cards),
        gains_flying_if_the_hand_is_still_small,
        "Whenever this creature attacks, if defending player has two or fewer cards in hand, it gains flying until end of turn.",
    )],
    adventure: Some(&HARVEST_FEAR),
    ..oracle::REAPER_OF_NIGHT
};

pub static EXTRA: &[&CardDef] = &[&HARVEST_FEAR];
