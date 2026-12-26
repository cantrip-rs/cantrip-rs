use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, targets};
use cantrip_oracle as oracle;

/// "+1: Add {R}{R}. Chandra deals 2 damage to target player." It has a target, so it is no mana ability (CR 605.1a).
fn mana_and_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::R, 2);
    damage_target(g, item, 0, 2);
    Ok(())
}

/// "−7: Chandra deals 10 damage to target player and each creature and planeswalker they control." One damage event (CR 120.2);
/// only the player is targeted. A permanent that is both a creature and a planeswalker is dealt it once.
fn ten_to_player_and_theirs(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let mut hits = vec![(item.object, Target::Player(player), 10)];
    for permanent in g.permanents_of(player) {
        let chars = g.chars(permanent);
        if chars.is(CardType::Creature) || chars.is(CardType::Planeswalker) {
            hits.push((item.object, Target::Object(permanent), 10));
        }
    }
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), mana_and_damage, "+1: Add {R}{R}. Chandra deals 2 damage to target player.").targets(&[targets::PLAYER]).produces_mana(),
        ability(loyalty(-3), effects::damage_first_target::<3>, "\u{2212}3: Chandra deals 3 damage to target creature or planeswalker.")
            .targets(&[targets::CREATURE_OR_PLANESWALKER]),
        ability(loyalty(-7), ten_to_player_and_theirs, "\u{2212}7: Chandra deals 10 damage to target player and each creature and planeswalker they control.")
            .targets(&[targets::PLAYER]),
    ],
    ..oracle::CHANDRA_BOLD_PYROMANCER
};
