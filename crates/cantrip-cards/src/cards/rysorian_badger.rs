use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

static EXILE: Question = Question::new(
    "ExileWithRysorianBadger",
    "exile the chosen creature cards?",
    "If you do, you gain 1 life for each card exiled and this creature assigns no combat damage this turn",
    "Exile",
    "Don't exile",
);

/// "Target creature card from defending player's graveyard" (CR 115.1, 508.5).
fn creature_card_in_defending_players_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_defending_players_graveyard(q, asker, t) && targets::card_in_graveyard(q, t, &[CardType::Creature])
}

/// "You may exile up to two target creature cards from defending player's graveyard. If you do, you gain 1 life for each card exiled this
/// way and this creature assigns no combat damage this turn." (CR 608.2c-d): the choice is made as the ability resolves. With no
/// card to exile there is nothing to choose, so neither consequence follows.
fn may_exile_gain_life_and_assign_no_combat_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = targets::legal_objects(g, item);
    if cards.is_empty() || !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&EXILE))? {
        return Ok(());
    }
    let exiled = g.exile_all(&cards).len() as i32;
    instruction(g, |g| {
        g.gain_life(item.controller, exiled);
        g.add_effect(item.object, item.object, EffectKind::NoCombatDamageAssignment, Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::UNBLOCKED, triggers::this_attacks_and_isnt_blocked),
        may_exile_gain_life_and_assign_no_combat_damage,
        "Whenever this creature attacks and isn't blocked, you may exile up to two target creature cards from defending player's graveyard. If you do, you gain 1 life for each card exiled this way and this creature assigns no combat damage this turn.",
    )
    .targets(&[target(creature_card_in_defending_players_graveyard).between(0, 2)])],
    ..oracle::RYSORIAN_BADGER
};
