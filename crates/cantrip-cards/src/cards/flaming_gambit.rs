use cantrip_api::*;
use cantrip_mechanics::{choose, effects::ask_may, flashback, select, targets};
use cantrip_oracle as oracle;

const TO_A_CREATURE: Question = Question::new(
    "DamageToYourCreatureInstead",
    "choose a creature you control to be dealt that damage instead?",
    "Otherwise the damage is dealt to the target",
    "Choose a creature",
    "Don't",
)
.no_default();

/// "Flaming Gambit deals X damage to target player or planeswalker. That player or that planeswalker's controller may choose a creature
/// they control and have Flaming Gambit deal that damage to it instead" (CR 608.2c, 608.2d, 120.3): the choice is made as this resolves,
/// before the damage is dealt, and the creature is not a target. Nothing is asked or dealt if the target is no longer legal (CR 608.2b).
fn deal_x_there_or_to_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.target_legal(item, 0) {
        return Ok(());
    }
    let mut dealt_to = g.state().target(item, 0);
    let who = match dealt_to {
        Target::Player(player) => player,
        Target::Object(planeswalker) => g.controller(planeswalker),
        _ => return Ok(()),
    };
    let creatures: Vec<ObjectId> = g.permanents_of(who).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    if !creatures.is_empty() && ask_may(g, who, item.object, Purpose::Ask(&TO_A_CREATURE))? {
        let chosen = choose::select(g, who, item.object, Purpose::Choose, creatures, select::creature_permanents(select::exactly(1)))?;
        if let Some(&creature) = chosen.first() {
            dealt_to = Target::Object(creature);
        }
    }
    g.damage(item.object, dealt_to, item.x as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER_OR_PLANESWALKER], deal_x_there_or_to_a_creature),
    ways: &[flashback::way(cost("{X}{R}{R}"), "Flashback {X}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    ..oracle::FLAMING_GAMBIT
};
