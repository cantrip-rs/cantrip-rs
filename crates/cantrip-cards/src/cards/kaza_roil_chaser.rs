use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, library, permanents_with_subtype_you_control};
use cantrip_oracle as oracle;

/// "The next instant or sorcery spell you cast this turn costs {X} less to cast, where X is the number of Wizards you control as this
/// ability resolves." (CR 611.2a, 601.2f, 608.2h): X is fixed here. Each activation makes an effect of its own, and one spell uses up all
/// of them. The word Wizard is read through this card's text (CR 612.2).
fn next_instant_or_sorcery_costs_less(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let wizard = g.words(item.object).subtype(Subtype::Wizard);
    let wizards = permanents_with_subtype_you_control(g, item.controller, wizard) as u32;
    g.spells_cost_this_turn_by(item, item.controller, 0, wizards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        next_instant_or_sorcery_costs_less,
        "{T}: The next instant or sorcery spell you cast this turn costs {X} less to cast, where X is the number of Wizards you control as this ability resolves.",
    )],
    lasting_cost_changes: &[LastingCostChange {
        text: "The next instant or sorcery spell you cast this turn costs less to cast, by the number of Wizards you controlled as the ability resolved.",
        change: cost_reduction::spells_cost_less_by_the_number_fixed,
        next: Some(library::instant_or_sorcery_card),
    }],
    ..oracle::KAZA_ROIL_CHASER
};
