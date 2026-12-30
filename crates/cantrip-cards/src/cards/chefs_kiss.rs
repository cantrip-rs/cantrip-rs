use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target spell that targets only a single permanent or player" (CR 115.1, 115.9).
fn spell_that_targets_only_one(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(_)) && targets::targets_only_a_single_permanent_or_player(q, asker, t)
}

/// "Gain control of target spell that targets only a single permanent or player. Copy it, then reselect the targets at random for the
/// spell and the copy. The new targets can't be you or a permanent you control." (CR 112.2, 707.10): each target of the spell and of
/// every copy made - an additional one of Twinning Staff's too, whatever was chosen for it with the Staff (the owner's ruling,
/// 2026-12-29) - is picked at random among its legal ones that are neither the caster nor theirs, the present one included (ruling on
/// Grip of Chaos, the same words: "it may still choose the original one"); with none it stays as it is. Nobody chooses.
fn kiss(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    g.change_controller(spell, you);
    g.end_sentence();
    let copies = g.copy_spell_times(spell, you, false, 1)?;
    let not_you_or_yours = |q: &dyn Query, t: Target| match t {
        Target::Object(id) => !targets::permanent(q, id) || q.controller(id) != you,
        other => other != Target::Player(you),
    };
    for one in core::iter::once(spell).chain(copies) {
        g.reselect_targets_at_random(Target::Object(one), &not_you_or_yours);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(spell_that_targets_only_one)], kiss),
    ..oracle::CHEFS_KISS
};
