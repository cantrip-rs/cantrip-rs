use cantrip_api::*;
use cantrip_api::select::{Choice, SelectFn, Verdict};
use cantrip_mechanics::{choose, effects, players, select, triggers};
use cantrip_oracle as oracle;

/// "An artifact, creature, enchantment, land, or planeswalker" (CR 205.2a): a permanent with any of those card types - a
/// battle with none of them is not one.
fn artifact_creature_enchantment_land_or_planeswalker(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |id| {
        let chars = q.chars(id);
        [CardType::Artifact, CardType::Creature, CardType::Enchantment, CardType::Land, CardType::Planeswalker].into_iter().any(|t| chars.is(t))
    })
}

/// What Braids's controller may sacrifice: up to one, so choosing none is declining (CR 608.2d).
const YOURS: select::Selection = select::Selection::of(
    select::up_to(1),
    &[select::part(&(artifact_creature_enchantment_land_or_planeswalker as SelectFn), 0, "")],
)
.called("artifact, creature, enchantment, land, or planeswalker");

/// "A permanent ... that shares a card type with it" (CR 205.2a): a card type of the permanent Braids's controller sacrificed,
/// `sacrificed` its id, read as it last existed on the battlefield (CR 608.2h) - an artifact creature lets an artifact or a
/// creature be chosen (the ruling).
fn shares_a_card_type_with(q: &dyn Query, choice: &Choice, sacrificed: u32) -> Verdict {
    let types = q.state().last_known(ObjectId(sacrificed)).map_or(TypeSet::NONE, |known| known.types);
    Verdict::each(choice, |id| {
        let chars = q.chars(id);
        types.iter().any(|t| chars.is(t))
    })
}

/// "At the beginning of your end step, you may sacrifice an artifact, creature, enchantment, land, or planeswalker. If you do,
/// each opponent may sacrifice a permanent of their choice that shares a card type with it. For each opponent who doesn't, that
/// player loses 2 life and you draw a card."
///
/// "If you do" is what was actually sacrificed (CR 608.2c). Each opponent in turn order chooses whether to sacrifice, and which,
/// and then every chosen permanent is sacrificed at once (CR 101.4, 701.21a); a player with nothing that shares a type, or nothing
/// they can sacrifice, is asked nothing and doesn't. An opponent who has left the game is not one of "each opponent" (CR 800.4a).
/// Every opponent who didn't loses 2 life, all of them at once (CR 101.4, 119.3), and you draw a card for each (CR 121.2).
fn sacrifice_to_punish(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let sacrificed = effects::may_sacrifice(g, you, item.object, YOURS)?;
    let Some(&it) = sacrificed.permanents().first() else { return Ok(()) };
    let rule = select::Selection::new(select::up_to(1))
        .with(select::part(&(shares_a_card_type_with as SelectFn), it.0, "that shares a card type with the sacrificed permanent"))
        .called("permanent");
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| g.state().opponents(you).any(|o| o == p)).collect();
    let mut chosen: Vec<(PlayerId, ObjectId)> = Vec::new();
    for &opponent in &opponents {
        if players::reached(g, opponent) {
            let permanents = g.permanents_of(opponent);
            chosen.extend(choose::select(g, opponent, item.object, Purpose::Sacrifice, permanents, rule.clone())?.into_iter().map(|id| (opponent, id)));
        }
    }
    let left = g.sacrifice_each(&chosen);
    let didnt: Vec<(PlayerId, i32)> = opponents
        .into_iter()
        .filter(|&p| g.state().in_game(p) && !chosen.iter().any(|&(who, id)| who == p && left.permanents().contains(&id)))
        .map(|p| (p, 2))
        .collect();
    g.lose_life_together(&didnt);
    g.draw(you, didnt.len() as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        sacrifice_to_punish,
        "At the beginning of your end step, you may sacrifice an artifact, creature, enchantment, land, or planeswalker. If you do, each opponent may sacrifice a permanent of their choice that shares a card type with it. For each opponent who doesn't, that player loses 2 life and you draw a card.",
    )],
    ..oracle::BRAIDS_ARISEN_NIGHTMARE
};
