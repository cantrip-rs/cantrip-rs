use cantrip_api::*;
use cantrip_mechanics::{chosen_type, lands, mana, statics};
use cantrip_oracle as oracle;

/// "This land enters tapped unless you control two or fewer other lands. As this land enters, choose a basic land type."
/// (CR 614.1d, 614.12a).
fn tapped_unless_few_lands_and_choose(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    mana::enters_tapped_unless_two_or_fewer_other_lands(g, entering)?;
    chosen_type::choose_type_among(g, entering, lands::BASIC_LAND_TYPES.to_vec())?;
    Ok(())
}

/// "Mana abilities of this land cost an additional 1 life to activate." (CR 118.8, 602.2b, 605.1a): every activated mana
/// ability it has, the chosen type's intrinsic one (CR 305.6) and any it gains, and only its own (the rulings). The core
/// asks cost changes of mana abilities too (CR 605.3).
fn mana_abilities_cost_one_life(q: &dyn Query, source: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Ability(permanent, ability, _) = costed else { return CostDelta::NONE };
    if permanent == source && q.activated_ability(ability).is_some_and(|d| d.is_mana_ability()) { CostDelta::life(1) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef {
    enters: Some(tapped_unless_few_lands_and_choose),
    statics: &[static_ability(Layer::Type, statics::itself, chosen_type::add_chosen_type, "This land is the chosen type in addition to its other types.")],
    cost_changes: &[mana_abilities_cost_one_life],
    ..oracle::THRAN_PORTAL
};
