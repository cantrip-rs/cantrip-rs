use cantrip_api::select::SelectFn;
use cantrip_api::*;
use cantrip_mechanics::{history, prevention, select};
use cantrip_oracle as oracle;

const PREVENT: &str = "Prevent all damage that would be dealt to you this turn by a source of your choice that shares a color with the mana spent on this activation cost. (Colorless mana prevents no damage.)";

/// The colors of the mana spent on the activation `item` (CR 105.1, 601.2h by way of 602.2b); colorless mana has none (CR 105.2c).
/// Its own activation is the first of this ability recorded after it was put on the stack: a later one may be waiting above it, or
/// may have resolved already. A copy's cost was not paid, so nothing was spent on it (CR 707.10).
fn colors_spent(q: &dyn Query, item: &StackItem) -> ColorSet {
    let own = |r: &Record| r.serial >= item.since && matches!(r.event, Event::AbilityActivated { source, ability, .. } if source == item.object && ability == item.ability);
    let Some(paid) = q.history().all().iter().position(own).filter(|_| !item.copied) else { return ColorSet(0) };
    let spent = history::mana_spent_activating(q, paid, item.object);
    spent.into_iter().filter(|&(_, amount, _)| amount > 0).filter_map(|(mana, ..)| mana.color()).fold(ColorSet(0), ColorSet::with)
}

/// "A source ... that shares a color with the mana spent" (CR 609.7a), the colors of the mana as `ColorSet` bits.
fn shares_a_color(q: &dyn Query, choice: &Choice, colors: u32) -> Verdict {
    Verdict::each(choice, |source| Color::ALL.iter().any(|&c| ColorSet(colors as u8).has(c) && q.damage_source_chars(source).colors.has(c)))
}

/// Damage from the chosen source, if it still shares a color with the mana spent as it would deal the damage (CR 609.7b).
fn from_it_while_it_shares_a_color<const COLORS: u8>(q: &dyn Query, _: &Asker, chosen: ObjectId, d: &DamageEvent) -> bool {
    prevention::by_chosen_source(q, chosen, d) && q.damage_source_chars(d.source).colors.intersects(ColorSet(COLORS))
}

const fn shield<const COLORS: u8>() -> GrantedPreventionDef {
    GrantedPreventionDef { applies: from_it_while_it_shares_a_color::<COLORS>, text: PREVENT, ..prevention::FROM_CHOSEN_SOURCE }
}

/// The source is chosen as the ability resolves, not targeted (CR 609.7a); with none that shares a color, nothing is prevented. The
/// prevention made is the one listed at the place the colors spent have as `ColorSet` bits.
fn prevent_from_a_source_sharing_a_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let colors = colors_spent(g, item).0;
    let rule = prevention::SOURCE
        .called("source of damage that shares a color with the mana spent")
        .with(select::part(&(shares_a_color as SelectFn), u32::from(colors), ""));
    let Some(source) = prevention::choose_source(g, item, rule)? else { return Ok(()) };
    let kind = EffectKind::Prevention { card: item.ability.card, index: colors, to: Target::Player(item.controller), shield: Shield::All };
    g.add_effect(item.object, source, kind, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(life(1)),
        prevent_from_a_source_sharing_a_color,
        "{1}, Pay 1 life: Prevent all damage that would be dealt to you this turn by a source of your choice that shares a color with the mana spent on this activation cost. (Colorless mana prevents no damage.)",
    )],
    // One for each set of colors, at the place of its bits: what was spent stays with the prevention for its recheck.
    granted_preventions: &[
        shield::<0>(), shield::<1>(), shield::<2>(), shield::<3>(), shield::<4>(), shield::<5>(), shield::<6>(), shield::<7>(),
        shield::<8>(), shield::<9>(), shield::<10>(), shield::<11>(), shield::<12>(), shield::<13>(), shield::<14>(), shield::<15>(),
        shield::<16>(), shield::<17>(), shield::<18>(), shield::<19>(), shield::<20>(), shield::<21>(), shield::<22>(), shield::<23>(),
        shield::<24>(), shield::<25>(), shield::<26>(), shield::<27>(), shield::<28>(), shield::<29>(), shield::<30>(), shield::<31>(),
    ],
    ..oracle::PROTECTIVE_SPHERE
};
