use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

fn creatures_of(q: &dyn Query, player: PlayerId) -> Vec<ObjectId> {
    q.permanents_of(player).into_iter().filter(|&id| q.chars(id).is(CardType::Creature)).collect()
}

/// "Angrath deals 1 damage to target opponent or planeswalker and each creature that player or that planeswalker's controller
/// controls." (CR 120.3, 608.2b): all at once, and none at all if the target is no longer legal.
fn damage_them_all(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.target_legal(item, 0) {
        return Ok(());
    }
    let target = item.target(0);
    let player = match target {
        Target::Player(player) => player,
        Target::Object(planeswalker) => g.controller(planeswalker),
        _ => return Ok(()),
    };
    let mut hits = vec![(item.object, target, 1)];
    hits.extend(creatures_of(g, player).into_iter().map(Target::Object).filter(|&creature| creature != target).map(|creature| (item.object, creature, 1)));
    g.damage_together(&hits);
    Ok(())
}

/// "Target Pirate card from your graveyard" (CR 115.1, 205.3m).
fn pirate_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Pirate])
}

/// "Destroy all creatures target opponent controls. Angrath deals damage to that player equal to their total power." (CR 608.2c,
/// 608.2h): the power each last had on the battlefield, the creatures that were not destroyed included and a negative power
/// subtracted (the rulings).
fn destroy_and_burn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures = creatures_of(g, opponent);
    g.destroy_all(&creatures);
    let total: i64 = creatures.iter().map(|&creature| i64::from(targets::power_or_last_known(g, creature))).sum();
    g.damage(item.object, Target::Player(opponent), total.max(0) as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(2),
            damage_them_all,
            "+2: Angrath deals 1 damage to target opponent or planeswalker and each creature that player or that planeswalker's controller controls.",
        )
        .targets(&[targets::OPPONENT_OR_PLANESWALKER]),
        ability(loyalty(-3), effects::return_first_target_to_battlefield, "\u{2212}3: Return target Pirate card from your graveyard to the battlefield.")
            .targets(&[target(pirate_card_in_your_graveyard)]),
        ability(
            loyalty(-11),
            destroy_and_burn,
            "\u{2212}11: Destroy all creatures target opponent controls. Angrath deals damage to that player equal to their total power.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::ANGRATH_MINOTAUR_PIRATE
};
