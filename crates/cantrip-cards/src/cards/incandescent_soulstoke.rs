use cantrip_api::*;
use cantrip_mechanics::{delayed, hand, lands, statics};
use cantrip_oracle as oracle;

/// "You may put an Elemental creature card from your hand onto the battlefield. That creature gains haste until end of turn.
/// Sacrifice it at the beginning of the next end step." (CR 603.7c): "Elemental" read through this card's words (CR 612.2).
fn put_an_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let elemental = g.words(item.object).subtype(Subtype::Elemental);
    let eligible = |c: &Chars| c.is(CardType::Creature) && c.has_subtype(elemental);
    let Some(put) = hand::may_put_onto_battlefield(g, item.controller, item.object, eligible)? else { return Ok(()) };
    if !g.is_on_battlefield(put) {
        return Ok(());
    }
    g.end_sentence();
    cantrip_mechanics::haste_until_end_of_turn(g, item.object, put);
    g.end_sentence();
    delayed::at_next_end_step(g, item, 0, Target::Object(put));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Elemental) }>,
        statics::plus_pt::<1, 1>,
        "Other Elemental creatures you control get +1/+1.",
    )],
    abilities: &[ability(
        cost("{1}{R}, {T}"),
        put_an_elemental,
        "{1}{R}, {T}: You may put an Elemental creature card from your hand onto the battlefield. That creature gains haste until end of turn. Sacrifice it at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(delayed::sacrifice_subject, "Sacrifice it.")],
    ..oracle::INCANDESCENT_SOULSTOKE
};
