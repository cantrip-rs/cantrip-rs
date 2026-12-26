use cantrip_api::*;
use cantrip_mechanics::{choose_color_among, damage_target, effects, hand, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// {U}, {R}, or {W}.
const JESKAI: ColorSet = ColorSet(ColorSet::of(Color::Blue).0 | ColorSet::of(Color::Red).0 | ColorSet::of(Color::White).0);

/// +1: "You gain 2 life. Add {U}, {R}, or {W}. Spend this mana only to cast a noncreature spell." (CR 106.6): the color is chosen as
/// this resolves, and a loyalty ability uses the stack though it adds mana (CR 605.1a).
fn gain_2_and_add_mana_for_noncreatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.gain_life(you, 2);
    g.end_sentence();
    let color = choose_color_among(g, you, item.object, JESKAI, ColorUse::AddMana)?;
    g.add_restricted_mana(you, color.mana(), 1, ManaRestriction::NONCREATURE_SPELLS);
    Ok(())
}

/// −2: "Draw a card, then you may discard a card. When you discard a nonland card this way, ..." (CR 603.12, 608.2d): the reflexive
/// ability is about the card discarded, whose mana value it reads.
fn draw_then_may_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    for card in effects::loot_maybe_discarding(g, you, item.object)? {
        if hand::discarded_nonland_card(g, card) {
            g.reflexive_trigger(item.object, you, AbilityRef::delayed(item.ability.card, 0), Target::Object(card));
        }
    }
    Ok(())
}

/// "Narset deals damage equal to that card's mana value to target creature or planeswalker" (CR 202.3): the mana value the card has
/// where the discard put it, X in its cost being 0 (CR 202.3e), whether or not Narset is still there (CR 113.7a).
fn damage_equal_to_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(card) = item.subject else { return Ok(()) };
    let mana_value = g.mana_value(card);
    damage_target(g, item, 0, mana_value);
    Ok(())
}

/// −6: "You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Narset of the Ancient Way emblem",
    has_cost: false,
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::noncreature_spell_you_cast),
        effects::damage_first_target::<2>,
        "Whenever you cast a noncreature spell, this emblem deals 2 damage to any target.",
    )
    .targets(&[targets::ANY])],
    text: "Whenever you cast a noncreature spell, this emblem deals 2 damage to any target.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            gain_2_and_add_mana_for_noncreatures,
            "+1: You gain 2 life. Add {U}, {R}, or {W}. Spend this mana only to cast a noncreature spell.",
        )
        .produces_mana(),
        ability(
            loyalty(-2),
            draw_then_may_discard,
            "\u{2212}2: Draw a card, then you may discard a card. When you discard a nonland card this way, Narset deals damage equal to that card's mana value to target creature or planeswalker.",
        ),
        ability(
            loyalty(-6),
            emblem,
            "\u{2212}6: You get an emblem with \"Whenever you cast a noncreature spell, this emblem deals 2 damage to any target.\"",
        ),
    ],
    delayed: &[delayed_trigger(
        damage_equal_to_its_mana_value,
        "When you discard a nonland card this way, Narset deals damage equal to that card's mana value to target creature or planeswalker.",
    )
    .targets(&[targets::CREATURE_OR_PLANESWALKER])],
    ..oracle::NARSET_OF_THE_ANCIENT_WAY
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
