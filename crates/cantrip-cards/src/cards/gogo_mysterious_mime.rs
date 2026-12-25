use cantrip_api::*;
use cantrip_mechanics::{combat, copy, targets, triggers};
use cantrip_oracle as oracle;

const BECOME_COPY: Question =
    Question::new("BecomeCopy", "have Gogo become a copy of that creature until end of turn?", "If you do, both get +2/+0 and haste and attack this turn if able", "Become a copy", "Don't");

/// "You may have Gogo become a copy of another target creature you control until end of turn, except its name is Gogo, Mysterious
/// Mime. If you do, Gogo and that creature each get +2/+0 and gain haste until end of turn and attack this turn if able" (CR 707.9b,
/// 608.2c, 508.1d). The bonus and the haste are no part of the copy.
fn may_mime_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let exception = |copied: Copiable| copied.named("Gogo, Mysterious Mime");
    if !copy::this_may_become_a_copy_of(g, item, creature, exception, Duration::EndOfTurn, &BECOME_COPY)? {
        return Ok(());
    }
    g.end_sentence();
    instruction(g, |g| {
        for id in [item.object, creature] {
            g.add_effect(item.object, id, EffectKind::Pump(2, 0), Duration::EndOfTurn);
            g.add_effect(item.object, id, EffectKind::AddKeywords(Keywords::of(&[Keyword::Haste])), Duration::EndOfTurn);
            g.add_lasting_rule(item, 0, Target::Object(id), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        may_mime_a_creature,
        "At the beginning of combat on your turn, you may have Gogo become a copy of another target creature you control until end of turn, except its name is Gogo, Mysterious Mime. If you do, Gogo and that creature each get +2/+0 and gain haste until end of turn and attack this turn if able.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    lasting_rules: &[LastingRule { text: "Gogo and that creature attack this turn if able.", ..combat::MUST_ATTACK_THIS_TURN }],
    ..oracle::GOGO_MYSTERIOUS_MIME
};
