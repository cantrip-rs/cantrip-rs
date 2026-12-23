use cantrip_api::select::part;
use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets, triggers};
use cantrip_oracle as oracle;

/// The colors of the cards exiled with an object (CR 105.2, 607.3).
fn exiled_colors(q: &dyn Query, by: Linked) -> ColorSet {
    q.exiled_with(by).into_iter().fold(ColorSet::NONE, |colors, card| ColorSet(colors.0 | q.chars(card).colors.0))
}

/// A source of one of the colors `bits` (a `ColorSet`'s).
fn of_one_of_these_colors(q: &dyn Query, choice: &Choice, bits: u32) -> Verdict {
    Verdict::each(choice, |id| q.damage_source_chars(id).colors.intersects(ColorSet(bits as u8)))
}

/// "Prevent all damage that would be dealt this turn by a source of your choice that shares a color with the exiled card" (CR
/// 609.7a, 615.1): the source is chosen as this resolves. A colorless card shares a color with nothing, and neither does no
/// card, so then there is no source to choose.
fn prevent_all_from_a_source(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let colors = exiled_colors(&*g, g.linked(item));
    let rule = prevention::SOURCE.with(part(&(of_one_of_these_colors as SelectFn), u32::from(colors.0), ""));
    let Some(source) = prevention::choose_source(g, item, rule)? else { return Ok(()) };
    let effect = EffectKind::Prevention { card: item.ability.card, index: 0, to: Target::None, shield: Shield::All };
    g.add_effect(item.object, source, effect, Duration::EndOfTurn);
    Ok(())
}

/// The chosen source's damage, while it still shares a color with the exiled card (CR 609.7b).
fn from_the_chosen_source_sharing_a_color(q: &dyn Query, asker: &Asker, chosen: ObjectId, d: &DamageEvent) -> bool {
    prevention::by_chosen_source(q, chosen, d) && q.damage_source_chars(d.source).colors.intersects(exiled_colors(q, q.linked_to(asker)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::may_exile_first_target_with_this,
            "Imprint \u{2014} When this artifact enters, you may exile target card from a graveyard.",
        )
        .targets(&[targets::CARD_IN_A_GRAVEYARD]),
        ability(
            cost("{2}, {T}"),
            prevent_all_from_a_source,
            "{2}, {T}: Prevent all damage that would be dealt this turn by a source of your choice that shares a color with the exiled card.",
        ),
    ],
    granted_preventions: &[GrantedPreventionDef {
        applies: from_the_chosen_source_sharing_a_color,
        text: "Prevent all damage that would be dealt this turn by a source of your choice that shares a color with the exiled card.",
        ..prevention::FROM_CHOSEN_SOURCE
    }],
    ..oracle::MOURNERS_SHIELD
};
