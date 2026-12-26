use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "That spell targets a commander you control" (CR 115.1, 903.3d): a permanent on the battlefield that is a commander, whoever owns it,
/// and that `you` control; a commander spell on the stack is none (ruling 2022-06-10).
fn targets_a_commander_of(q: &dyn Query, spell: Target, you: PlayerId) -> bool {
    targets::spell_with_a_target(q, spell, |t| {
        matches!(t, Target::Object(id) if targets::permanent(q, id) && q.obj(id).commander && q.controller(id) == you)
    })
}

/// "Counter target spell. If that spell targets a commander you control, instead counter that spell, scry 2, then draw a card." (CR 701.6a,
/// 701.22a, 121.1): what the spell targets is read before it is countered and off the stack. The scry and the draw follow even if the
/// spell can't be countered.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let targeted_commander = targets_a_commander_of(&*g, item.target(0), item.controller);
    effects::counter_first_target(g, item)?;
    if targeted_commander { effects::scry_then_draw::<2>(g, item) } else { Ok(()) }
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::BANES_CONTINGENCY };
