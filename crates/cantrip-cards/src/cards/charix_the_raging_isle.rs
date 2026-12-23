use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, pump};
use cantrip_oracle as oracle;

/// "Spells your opponents cast that target Charix cost {2} more to cast." The caster is an opponent of Charix's controller and
/// the spell's chosen targets include Charix (CR 601.2c, 601.2f). Activated abilities are not spells and are not taxed.
fn tax(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, targets: &[Target]) -> CostDelta {
    let Costed::Spell(_) = costed else { return CostDelta::NONE };
    if !q.state().opponents(q.controller(source)).any(|p| p == player) || !targets.contains(&Target::Object(source)) {
        return CostDelta::NONE;
    }
    CostDelta::more(2)
}

/// "{3}: Charix gets +X/-X until end of turn, where X is the number of Islands you control." X is counted once as the ability
/// resolves (CR 608.2h); a land with the Island subtype counts whatever other types or subtypes it has. The word "Island" is read
/// through Charix's own text, so a text-changing effect on Charix changes the subtype counted (CR 612.2).
fn this_gets_plus_x_minus_x_for_the_islands_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let island = g.words(item.object).subtype(Subtype::Island);
    let islands = permanents_with_subtype_you_control(g, item.controller, island) as i32;
    pump(g, item.object, item.object, islands, -islands);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}"),
        this_gets_plus_x_minus_x_for_the_islands_you_control,
        "{3}: Charix gets +X/-X until end of turn, where X is the number of Islands you control.",
    )],
    cost_changes: &[tax],
    ..oracle::CHARIX_THE_RAGING_ISLE
};
