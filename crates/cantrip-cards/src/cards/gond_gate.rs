use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Gates you control" about to be on the battlefield under this ability's controller (CR 614.1d, 614.12): a permanent that would
/// be a Gate there. Never this land as it enters, nor what enters beside it: it affects a group, not only itself (CR 614.12). "Gate"
/// is read through this land's words (CR 612.2).
fn a_gate_you_control_enters(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let Proposal::ZoneChange(z) = proposal else { return false };
    z.to.is(ZoneKind::Battlefield) && z.controller == asker.controller && q.chars(z.object).has_subtype(q.words(asker.source).subtype(Subtype::Gate))
}

fn enters_untapped(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.tapped = false;
    }
}

/// "Any color that a Gate you control could produce" (CR 106.7): the colors the abilities of those Gates could produce, whatever
/// their costs, this land among them. Colorless is no color (CR 106.1b).
fn colors_your_gates_could_produce(q: &dyn Query, me: &Asker) -> ColorSet {
    let gate = q.words(me.source).subtype(Subtype::Gate);
    let mut colors = ColorSet::NONE;
    for id in q.permanents_of(me.controller) {
        if q.chars(id).has_subtype(gate) {
            colors.0 |= q.producible_types(id).0.0;
        }
    }
    colors
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(ReplacementKind::ZoneChange, a_gate_you_control_enters, enters_untapped, "Gates you control enter untapped")],
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color that a Gate you control could produce.").colors_from(colors_your_gates_could_produce),
    ],
    ..oracle::GOND_GATE
};
