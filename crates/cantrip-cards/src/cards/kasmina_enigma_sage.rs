use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, tokens};
use cantrip_oracle as oracle;

fn other_planeswalkers_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source && so_far.is(CardType::Planeswalker) && q.state().obj(affected).controller == q.state().obj(source).controller
}

/// "... has the loyalty abilities of Kasmina" (CR 606.1, 613.1f): each activated ability with a loyalty symbol in its cost that Kasmina
/// has before the ability-adding effects apply (one that another effect gives her is not passed on). The other planeswalker is the source
/// of its own: it pays with its loyalty and "this planeswalker" is it.
fn loyalty_abilities_of_this(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    for ability in view.chars(source).abilities() {
        if matches!(view.cards().ability(ability), AbilityDef::Activated(a) if a.cost.is_loyalty()) {
            chars.grant_ability_from(ability, source);
        }
    }
}

/// "An instant or sorcery card that shares a color with [it]" (CR 105.2): a card of either type with one of the colors of the set `colors`.
fn instant_or_sorcery_of_a_color(q: &dyn Query, choice: &Choice, colors: u32) -> Verdict {
    Verdict::each(choice, |card| {
        let chars = q.chars(card);
        (chars.is(CardType::Instant) || chars.is(CardType::Sorcery)) && u32::from(chars.colors.0) & colors != 0
    })
}

/// The last ability. "This planeswalker" is the one whose ability it is, Kasmina or another she gave it to, as it last existed on the
/// battlefield if it has left (CR 608.2h); a colorless one shares a color with nothing. The search may find nothing (CR 701.23b),
/// the shuffle happens either way, and the card is cast now or stays exiled (CR 608.2g).
fn search_and_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let colors = u32::from(g.chars(item.object).colors.0);
    let rule = select::cards(select::up_to(1))
        .with(select::part(&(instant_or_sorcery_of_a_color as SelectFn), colors, "of one of those colors"))
        .called("instant or sorcery");
    let found = library::search(g, you, you, item.object, SearchDestination::Exile, rule)?;
    let exiled: Vec<ObjectId> = found.into_iter().map(|card| g.exile(card)).collect();
    g.shuffle(you);
    g.end_sentence();
    if let Some(&card) = exiled.first() {
        effects::may_cast_without_paying(g, you, card)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), effects::scry_one, "+2: Scry 1."),
        ability(
            loyalty_minus_x(),
            tokens::create_a_fractal_with_x_counters,
            "\u{2212}X: Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it.",
        ),
        ability(
            loyalty(-8),
            search_and_cast,
            "\u{2212}8: Search your library for an instant or sorcery card that shares a color with this planeswalker, exile that card, then shuffle. You may cast that card without paying its mana cost.",
        ),
    ],
    statics: &[static_ability(
        Layer::Ability,
        other_planeswalkers_you_control,
        loyalty_abilities_of_this,
        "Each other planeswalker you control has the loyalty abilities of Kasmina.",
    )],
    ..oracle::KASMINA_ENIGMA_SAGE
};

pub static EXTRA: &[&CardDef] = &[&tokens::FRACTAL];
