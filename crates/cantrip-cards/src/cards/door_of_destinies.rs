use cantrip_api::*;
use cantrip_oracle as oracle;

fn charge(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Charge, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(cantrip_mechanics::chosen_type::enters_choosing_a_creature_type),
    abilities: &[triggered(when_asked(EventMask::SPELL_CAST, cantrip_mechanics::chosen_type::you_cast_chosen_type), charge, "Whenever you cast a spell of the chosen type, put a charge counter on this artifact.")],
    statics: &[static_ability(Layer::PtModify, cantrip_mechanics::chosen_type::creatures_you_control_of_chosen_type, cantrip_mechanics::statics::plus_one_plus_one_per_charge_counter_on_this, "Creatures you control of the chosen type get +1/+1 for each charge counter on this artifact.")],
    ..oracle::DOOR_OF_DESTINIES
};
