use cantrip_api::*;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_mechanics::{haste_until_end_of_turn, lasting_rules, mentor, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/1 red Goblin creature token. That token gains haste until end of turn and attacks this combat if able." (CR 611.2a,
/// 508.1d): the haste and the requirement are effects of this ability on the token it made alone, the second sentence one
/// instruction of its own after the first's creation ends (CR 608.2c, `Game::one_instruction`); the requirement lasts until the
/// end of this combat.
fn goblin_with_haste_that_attacks(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let made = tokens::create(g, item.controller, &tokens::GOBLIN, 1)?;
    g.end_sentence();
    instruction(g, |g| {
        for token in made {
            haste_until_end_of_turn(g, item.object, token);
            g.add_lasting_rule(item, 0, Target::Object(token), Duration::EndOfCombat);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mentor::MENTOR,
        triggered(
            BEGINNING_OF_YOUR_COMBAT,
            goblin_with_haste_that_attacks,
            "At the beginning of combat on your turn, create a 1/1 red Goblin creature token. That token gains haste until end of turn and attacks this combat if able.",
        ),
    ],
    // "That token ... attacks this combat if able" (CR 508.1d, 611.2c): the token this ability made, named as the lasting rule starts.
    lasting_rules: &[LastingRule {
        text: "That token attacks this combat if able.",
        rule: LastingRuleKind::MustAttack,
        applies: lasting_rules::the_object_named,
    }],
    ..oracle::LEGION_WARBOSS
};
