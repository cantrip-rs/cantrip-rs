use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_mechanics::tokens::{self, CONSTRUCT};
use cantrip_oracle as oracle;

/// I: "This Saga gains '{T}: Add {C}.'", for as long as it stays (CR 611.2a).
fn chapter_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::Indefinite);
    Ok(())
}

/// II: "This Saga gains '{2}, {T}: Create a 0/0 colorless Construct ...'", independently of its lore counters.
fn chapter_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 1)), Duration::Indefinite);
    Ok(())
}

fn make_construct(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &CONSTRUCT, 1)?;
    Ok(())
}

/// "With mana cost {0} or {1}": the card's actual mana cost, not its mana value (the ruling: not {U}, not {X}), as its
/// characteristics give it (CR 202.1, 613.1: the card's own, or a copy effect's; none for one with no mana cost). The whole
/// cost is compared, so a cost of any other symbol - snow, monocolored hybrid {2/W}, whatever is printed next - is neither.
/// A card with no mana cost (CR 202.1b: an artifact land, Lotus Bloom) has neither either.
fn mana_cost_zero_or_one(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    const ZERO: ManaCost = mana("{0}");
    const ONE: ManaCost = mana("{1}");
    Verdict::each(choice, |card| {
        let chars = q.chars(card);
        let cost = mana_cost_of(&|c| q.card(c), q.obj(card), &chars);
        !chars.no_cost() && q.card(chars.card).has_cost && (cost == ZERO || cost == ONE)
    })
}

/// III: "Search your library for an artifact card with mana cost {0} or {1}, put it onto the battlefield, then shuffle."
/// An artifact card as the layers make it where it is (`select::ARTIFACT_CARD`, CR 613.1, 611.3a): a card an effect makes an
/// artifact in the library is one. It may be left unfound (CR 701.23b), and the library is shuffled either way.
fn chapter_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::ARTIFACT_CARD.with(select::part(&(mana_cost_zero_or_one as SelectFn), 0, "with mana cost {0} or {1}"));
    library::find_to_battlefield(g, item.controller, item.object, rule, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, chapter_one, "I \u{2014} This Saga gains \"{T}: Add {C}.\""),
        chapter(2, chapter_two, "II \u{2014} This Saga gains \"{2}, {T}: Create a 0/0 colorless Construct artifact creature token with 'This token gets +1/+1 for each artifact you control.'\""),
        chapter(3, chapter_three, "III \u{2014} Search your library for an artifact card with mana cost {0} or {1}, put it onto the battlefield, then shuffle."),
    ],
    delayed: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{2}, {T}"), make_construct, "{2}, {T}: Create a 0/0 colorless Construct artifact creature token with \"This token gets +1/+1 for each artifact you control.\""),
    ],
    ..oracle::URZAS_SAGA
};

pub static EXTRA: &[&CardDef] = &[&CONSTRUCT];
