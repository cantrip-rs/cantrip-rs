use cantrip_api::*;
use cantrip_mechanics::lasting_rules::creatures_that_player_controls;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// Both sentences are rules about the creatures that player controls as each is read (CR 611.2c, 508.1d, 502.3): the first until the
/// turn ends, the second in that player's next untap step alone, for every creature they control then, one that arrived after this
/// resolved included (the 2017-07-14 ruling).
fn attack_this_turn_and_dont_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.add_lasting_rule(item, 0, Target::Player(player), Duration::EndOfTurn);
    g.end_sentence();
    g.add_lasting_rule(item, 1, Target::Player(player), Duration::DuringNextUntapStepOf(player));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], attack_this_turn_and_dont_untap),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    lasting_rules: &[
        LastingRule {
            text: "Creatures target opponent controls attack this turn if able.",
            rule: LastingRuleKind::MustAttack,
            applies: creatures_that_player_controls,
        },
        LastingRule {
            text: "During that player's next untap step, creatures they control don't untap.",
            rule: LastingRuleKind::DoesntUntap,
            applies: creatures_that_player_controls,
        },
    ],
    ..oracle::IMAGINARY_THREATS
};
