use cantrip_api::*;
use cantrip_mechanics::{attach, choose, crew, select};
use cantrip_oracle as oracle;

/// "Vehicles you control become artifact creatures until end of turn. Choose a Dwarf you control. Attach any number of Equipment
/// you control to it." (CR 611.2c, 608.2d, 701.3a): the Vehicles are those there as it resolves; the Dwarf is chosen then, not a
/// target, among your permanents with that subtype (a Vehicle that is one included), the word read through this card's text
/// (CR 612.2). With no Dwarf nothing is attached; each Equipment that can't be attached stays where it is (CR 701.3b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crew::vehicles_you_control_become_artifact_creatures(g, item);
    g.end_sentence();
    let dwarf = g.words(item.object).subtype(Subtype::Dwarf);
    let dwarves: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(dwarf)).collect();
    let rule = select::cards(select::exactly(1)).called("Dwarf");
    let Some(&chosen) = choose::select(g, item.controller, item.object, Purpose::Choose, dwarves, rule)?.first() else {
        return Ok(());
    };
    attach::attach_any_number_of_equipment_to(g, item.controller, item.object, chosen)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::ARMED_AND_ARMORED };
