use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature and/or planeswalker cards in graveyards" (CR 115.1, 205.2a): anyone's graveyard.
fn creature_or_planeswalker_card_in_a_graveyard(q: &dyn Query, _: &Asker, t: Target) -> bool {
    targets::card_in_graveyard(q, t, &[CardType::Creature, CardType::Planeswalker])
}

/// "Command the Dreadhorde deals damage to you equal to the total mana value of those cards. Put them onto the battlefield under
/// your control." (CR 608.2b, 202.3): the cards still legal targets are counted and returned, the damage dealt first.
fn damage_you_then_put_them_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let total: u32 = targets::legal_objects(g, item).into_iter().map(|card| g.mana_value(card)).sum();
    if total > 0 {
        g.damage(item.object, Target::Player(item.controller), total);
    }
    g.end_sentence();
    effects::return_targets_to_battlefield(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(creature_or_planeswalker_card_in_a_graveyard).between(0, TargetSpec::ANY_NUMBER)], damage_you_then_put_them_onto_the_battlefield),
    ..oracle::COMMAND_THE_DREADHORDE
};
