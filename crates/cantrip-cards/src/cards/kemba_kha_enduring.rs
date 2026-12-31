use cantrip_api::*;
use cantrip_mechanics::statics::{equipped_creatures_you_control, plus_pt};
use cantrip_mechanics::triggers::this_or_another_of_subtype_you_control_enters;
use cantrip_mechanics::{lands, targets, tokens};
use cantrip_oracle as oracle;

/// "Attach up to one target Equipment you control to that creature" (CR 701.3a): the Equipment still a legal target (CR
/// 608.2b), to the Cat that entered if it is still on the battlefield (CR 400.7); one that can't be attached to it stays
/// where it is (CR 701.3b).
fn attach_to_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(equipment) = targets::object(g, item, 0)
        && let Some(creature) = item.subject.object()
        && targets::permanent(g, creature)
    {
        g.attach(equipment, creature);
    }
    Ok(())
}

fn create_a_cat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::CAT_2_2, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Cat) }>),
            attach_to_that_creature,
            "Whenever Kemba or another Cat you control enters, attach up to one target Equipment you control to that creature.",
        )
        .targets(&[up_to_one(targets::EQUIPMENT_YOU_CONTROL.filter)]),
        ability(cost("{3}{W}{W}"), create_a_cat, "{3}{W}{W}: Create a 2/2 white Cat creature token."),
    ],
    statics: &[static_ability(Layer::PtModify, equipped_creatures_you_control, plus_pt::<1, 1>, "Equipped creatures you control get +1/+1.")],
    ..oracle::KEMBA_KHA_ENDURING
};

pub static EXTRA: &[&CardDef] = &[&tokens::CAT_2_2];
