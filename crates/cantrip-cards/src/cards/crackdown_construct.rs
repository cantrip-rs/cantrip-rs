use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you activate an ability of an artifact or creature that isn't a mana ability" (CR 602.2, 605.3): an activation by you of
/// an ability of an artifact or creature on the battlefield - "artifact or creature" alone means a permanent, so cycling a creature card is
/// none (CR 109.2) - that is not a mana ability.
fn you_activate_an_ability_of_an_artifact_or_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (object, player, def) = triggers::activation(q, event)?;
    let types = q.chars(object);
    let permanent = def.from == ZoneKind::Battlefield && (types.is(CardType::Artifact) || types.is(CardType::Creature));
    if player == me.controller && permanent && !def.is_mana_ability() { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ABILITY_ACTIVATED, you_activate_an_ability_of_an_artifact_or_creature),
        effects::this_gets::<1, 1>,
        "Whenever you activate an ability of an artifact or creature that isn't a mana ability, this creature gets +1/+1 until end of turn.",
    )],
    ..oracle::CRACKDOWN_CONSTRUCT
};
