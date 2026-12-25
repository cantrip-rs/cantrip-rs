use cantrip_api::*;
use cantrip_mechanics::{combat, targets};
use cantrip_oracle as oracle;

/// "Target creature becomes red until end of turn and attacks this turn if able." (CR 611.2a, 611.2c, 508.1d): the one creature
/// the spell targeted becomes red (the colour change is a continuous effect from this spell that lasts until the end of the
/// turn) and must attack in every declaration of attackers this turn. Nothing happens if the target is gone as the spell resolves.
fn creature_becomes_red_and_attacks(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let kind = {
        let q: &dyn Query = g;
        EffectKind::SetColors(q.words(item.object).colors(ColorSet::of(Color::Red)))
    };
    instruction(g, |g| {
        g.add_effect(item.object, creature, kind, Duration::EndOfTurn);
        g.add_lasting_rule(item, 0, Target::Object(creature), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], creature_becomes_red_and_attacks),
    lasting_rules: &[LastingRule { text: "Target creature attacks this turn if able.", ..combat::MUST_ATTACK_THIS_TURN }],
    ..oracle::INCITE
};
