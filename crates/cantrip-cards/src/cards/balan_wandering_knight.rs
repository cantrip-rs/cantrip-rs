use cantrip_api::*;
use cantrip_mechanics::{attach, statics};
use cantrip_oracle as oracle;

fn itself_with_two_or_more_equipment(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && attach::equipment_count_attached_to(view, source) >= 2
}

/// "Attach all Equipment you control to Balan." (CR 701.3a): one that can't be attached to it stays where it is (CR 701.3b), and
/// this is no equip ability, so it isn't kept to a sorcery's timing.
fn attach_all_equipment_to_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let equipment = attach::equipment_controlled(g, item.controller);
    attach::attach_together(g, &equipment, item.object)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{W}"), attach_all_equipment_to_this, "{1}{W}: Attach all Equipment you control to Balan.")],
    statics: &[static_ability(
        Layer::Ability,
        itself_with_two_or_more_equipment,
        statics::have_double_strike,
        "Balan has double strike as long as two or more Equipment are attached to it.",
    )],
    ..oracle::BALAN_WANDERING_KNIGHT
};
