use cantrip_api::*;
use cantrip_mechanics::{replacements, sacrifice_chosen};
use cantrip_oracle as oracle;

/// "Sacrifice X lands. For each land sacrificed this way, draw a card. You may play X additional lands this turn. Lands you
/// control enter tapped this turn." (CR 107.3a, 701.21a, 305.2, 614.1d): with fewer than X lands every one is sacrificed, the
/// cards drawn count those that were, and the land plays are still X (the 2020-09-25 ruling).
fn lithoforming(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = item.x;
    let sacrificed = sacrifice_chosen(g, you, item.object, x, |c| c.is(CardType::Land))?;
    g.end_sentence();
    g.draw(you, sacrificed.permanents().len() as u32);
    g.end_sentence();
    g.additional_land_plays(item, x);
    g.end_sentence();
    replacements::make_replacement_this_turn(g, item)
}

/// A land that would enter untapped under the controller's control, judged as it would exist on the battlefield (CR 614.12).
fn your_land_would_enter_untapped(q: &dyn Query, me: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    let Proposal::ZoneChange(z) = proposal else { return false };
    z.to.is(ZoneKind::Battlefield) && !z.tapped && z.controller == me.controller && q.chars(z.object).is(CardType::Land)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], lithoforming),
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        your_land_would_enter_untapped,
        |q, me, _, proposal| replacements::opponents_enter_tapped_apply(q, me, proposal),
        "lands you control enter tapped this turn",
    )
    .text("Lands you control enter tapped this turn.")],
    ..oracle::NAHIRIS_LITHOFORMING
};
