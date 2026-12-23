use cantrip_api::*;
use cantrip_mechanics::triggers::{THIS_ENTERS, THIS_LEAVES};
use cantrip_mechanics::{effects, library, same_name, targets};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "ExileSameName",
    "exile the target and every other permanent with its name?",
    "They return to the battlefield when Detention Sphere leaves",
    "Exile them",
    "Don't",
);

/// "Target nonland permanent not named Detention Sphere" (CR 115.1, 201.2): a nonland permanent, whoever controls it, whose
/// name is not Detention Sphere, so the enchantment cannot target itself.
fn nonland_permanent_not_named_detention_sphere(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.is_on_battlefield(id)
        && !q.chars(id).is(CardType::Land)
        && !library::object_names(q, id).contains(&"Detention Sphere"))
}

/// "When this enchantment enters, you may exile target nonland permanent not named Detention Sphere and all other permanents
/// with the same name as that permanent." (CR 603.1, 201.2, 608.2b): the target and every other permanent sharing its name,
/// whoever controls them, are exiled together (CR 101.4) and remembered as exiled with this enchantment (CR 607.2a). The
/// target gone as the ability resolves exiles nothing (CR 608.2b); declining exiles nothing.
fn may_exile_same_name(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    let mut exiled = vec![target];
    for &id in g.state().battlefield() {
        if id != target && same_name(g, target, id) {
            exiled.push(id);
        }
    }
    g.exile_with(&exiled, g.linked(item), false);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            may_exile_same_name,
            "When this enchantment enters, you may exile target nonland permanent not named Detention Sphere and all other permanents with the same name as that permanent.",
        )
        .targets(&[target(nonland_permanent_not_named_detention_sphere)]),
        triggered(
            THIS_LEAVES,
            effects::return_exiled_to_battlefield,
            "When this enchantment leaves the battlefield, return the exiled cards to the battlefield under their owner's control.",
        ),
    ],
    ..oracle::DETENTION_SPHERE
};
