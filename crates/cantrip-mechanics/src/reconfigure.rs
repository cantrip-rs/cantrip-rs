//! Reconfigure [cost] (CR 702.151a): "[Cost]: Attach this permanent to another target creature you control. Activate only
//! as a sorcery. [Cost]: Unattach this permanent. Activate only if it's attached to a creature and only as a sorcery.
//! While attached, this permanent isn't a creature." Acquisition Octopus and Lion Sash print it.
//!
//! A card with reconfigure sets `reconfigure: true` (the core lets it stay attached), lists `attach(cost, text)` and
//! `unattach(cost, text)` among its `abilities` (`attach_one_of` and `unattach_one_of` where the [cost] is a choice) and `NOT_A_CREATURE_WHILE_ATTACHED` among its `statics`.

use crate::attach::attach_to_target;
use crate::impending::not_a_creature;
use cantrip_api::*;

/// "Attach this permanent to another target creature you control": the permanent itself is a creature until attached.
pub const fn attach(cost: ManaCost, text: &'static str) -> AbilityDef {
    attach_for(Cost::mana(cost), text)
}

/// `attach` where the [cost] is a choice between ways of paying it (CR 601.2b by way of 602.2b), as `attach::equip_one_of` is
/// for equip: "Reconfigure—Pay {2} or {E}{E}{E}" (Razorfield Ripper).
pub const fn attach_one_of(ways: &'static [ExtraCost], text: &'static str) -> AbilityDef {
    attach_for(Cost::NONE, text).pay_one_of(ways)
}

const fn attach_for(cost: Cost, text: &'static str) -> AbilityDef {
    ability(cost, attach_to_target, text)
        .sorcery_speed()
        .targets(&[crate::targets::OTHER_CREATURE_YOU_CONTROL])
}

fn unattach_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.unattach(item.object);
    Ok(())
}

fn is_attached(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).attached_to.is_some()
}

/// "Unattach this permanent": only if it is attached to a creature.
pub const fn unattach(cost: ManaCost, text: &'static str) -> AbilityDef {
    unattach_for(Cost::mana(cost), text)
}

/// `unattach` where the [cost] is a choice between ways of paying it, as in `attach_one_of`.
pub const fn unattach_one_of(ways: &'static [ExtraCost], text: &'static str) -> AbilityDef {
    unattach_for(Cost::NONE, text).pay_one_of(ways)
}

const fn unattach_for(cost: Cost, text: &'static str) -> AbilityDef {
    ability(cost, unattach_it, text)
        .sorcery_speed()
        .condition(is_attached)
}

/// "While attached, this isn't a creature" (CR 702.151b).
fn attached(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && q.state().obj(source).attached_to.is_some()
}

pub const NOT_A_CREATURE_WHILE_ATTACHED: StaticDef = static_ability(Layer::Type, attached, not_a_creature, "As long as this Equipment is attached to a creature, it isn't a creature.");
