use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

/// "The 'legend rule' doesn't apply to permanents you control" (CR 704.5j, 604.1).
fn permanent_you_control(q: &dyn Query, me: &Asker, legend: ObjectId) -> bool {
    q.controller(legend) == me.controller
}

/// Sakashima's other abilities, as the copy's exception adds them (CR 707.9a). Partner does nothing on the battlefield (CR 702.124).
pub static EXCEPTION: CardDef = CardDef {
    name: "Sakashima of a Thousand Faces (copy exception)",
    legend_rule_exempt: &[permanent_you_control],
    text: "The \"legend rule\" doesn't apply to permanents you control.\nPartner (You can have two commanders if both have partner.)",
    ..CardDef::BLANK
};

/// "You may have Sakashima enter as a copy of another creature you control, except it has Sakashima's other abilities" (CR 614.1c, 707.2,
/// 707.9a): a choice, not a target (CR 608.2d).
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    copy::enter_as_copy_of_creature_you_control(g, entry, |q, copy| copy.with_text(q.card_id(&EXCEPTION)))
}

pub static CARD: CardDef = CardDef {
    enters_as_copy: Some(enter_as_copy),
    legend_rule_exempt: &[permanent_you_control],
    ..oracle::SAKASHIMA_OF_A_THOUSAND_FACES
};

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];
