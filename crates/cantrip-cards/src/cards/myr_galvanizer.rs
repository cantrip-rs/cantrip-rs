use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "Untap each other Myr you control" (CR 701.26b): every other permanent the ability's controller controls that is a Myr as it
/// resolves, a creature or not, untapped together; Myr is a word of this card's text (CR 612.2).
fn untap_each_other_myr(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let myr = g.words(item.object).subtype(Subtype::Myr);
    let others: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| id != item.object && g.chars(id).has_subtype(myr)).collect();
    g.untap_together(&others);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Myr) }>,
        statics::plus_pt::<1, 1>,
        "Other Myr creatures you control get +1/+1.",
    )],
    abilities: &[ability(cost("{1}, {T}"), untap_each_other_myr, "{1}, {T}: Untap each other Myr you control.")],
    ..oracle::MYR_GALVANIZER
};
