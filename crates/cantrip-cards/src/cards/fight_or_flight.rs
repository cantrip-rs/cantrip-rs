use cantrip_api::*;
use cantrip_mechanics::{choose, lasting_rules, triggers};
use cantrip_oracle as oracle;

/// "Separate all creatures that player controls into two piles. Only creatures in the pile of their choice can attack this turn" (CR
/// 700.3, 508.1c, 611.2c): this enchantment's controller separates, "that player" chooses, and either pile may be empty. With no creature
/// there is nothing to separate or choose, and the rule still stops one that arrives later (the ruling: it is in neither pile).
fn only_the_pile_they_choose_can_attack(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(they) = item.subject else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.permanents_of(they).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let mut chosen = Vec::new();
    if !creatures.is_empty() {
        let (first, second) = choose::separate(g, Some(item.controller), item.object, creatures)?;
        chosen = choose::pile(g, they, item.object, first, second)?.0;
    }
    g.end_sentence();
    lasting_rules::about_a_choice(g, item, they, &chosen, [0, 0], Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_OPPONENTS_BEGINNING_OF_COMBAT,
        only_the_pile_they_choose_can_attack,
        "At the beginning of combat on each opponent's turn, separate all creatures that player controls into two piles. Only creatures in the pile of their choice can attack this turn.",
    )],
    lasting_rules: &[LastingRule {
        text: "Only creatures in the pile of their choice can attack this turn.",
        rule: LastingRuleKind::CantAttack,
        applies: |q, asker, about, id| lasting_rules::not_chosen_on_their_turn(q, asker, &CARD, about, id),
    }],
    ..oracle::FIGHT_OR_FLIGHT
};
