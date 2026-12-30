use cantrip_api::*;
use cantrip_mechanics::{effects, replacements};
use cantrip_oracle as oracle;

/// "Permanents enter tapped this turn." (CR 614.1d, 611.2a): a permanent of any controller entering the battlefield this turn
/// enters tapped. Judged as each permanent enters, so one that entered before the spell resolved is not touched.
fn permanent_entering_the_battlefield(_: &dyn Query, _: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.to.is(ZoneKind::Battlefield))
}

/// The tapping of that entry (CR 614.1d): the permanent is put onto the battlefield tapped.
fn enters_tapped(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &mut Proposal) {
    replacements::opponents_enter_tapped_apply(q, asker, proposal);
}

/// "Permanents enter tapped this turn. Draw a card." (CR 608.2c, 611.2a): the rule is made until the turn ends, then the card's
/// controller draws.
fn permanents_enter_tapped_this_turn_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    replacements::make_replacement_this_turn(g, item)?;
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], permanents_enter_tapped_this_turn_and_draw),
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        permanent_entering_the_battlefield,
        enters_tapped,
        "Permanents enter tapped this turn.",
    )
    .text("Permanents enter tapped this turn.")],
    ..oracle::DUE_RESPECT
};
