use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

const MAY_DEAL_DAMAGE: Question = Question::new(
    "Damage",
    "have {source} deal 1 damage to each creature without flying defending player controls?",
    "Chosen as the ability resolves",
    "Deal damage",
    "Don't",
);

/// "You may have it deal 1 damage to each creature without flying defending player controls" (CR 508.1m, 608.2d, 120.3): the
/// controller chooses as the ability resolves, and only on a yes is the damage dealt, to the creatures without flying the defending
/// player controls on the battlefield then, all at once; nothing happens if there is no defending player.
fn may_one_to_each_creature_without_flying_defending_player_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_DEAL_DAMAGE))? {
        return Ok(());
    }
    let Some(defender) = g.defending_player(item.object) else { return Ok(()) };
    let hits: Vec<(ObjectId, Target, u32)> = g
        .permanents_of(defender)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && !g.chars(id).keywords.has(Keyword::Flying))
        .map(|id| (item.object, Target::Object(id), 1))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        may_one_to_each_creature_without_flying_defending_player_controls,
        "Whenever this creature attacks, you may have it deal 1 damage to each creature without flying defending player controls.",
    )],
    ..oracle::SCALDING_SALAMANDER
};
