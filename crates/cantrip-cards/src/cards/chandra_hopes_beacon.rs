use cantrip_api::*;
use cantrip_mechanics::{choose_colors, copy, damage_each_target, targets, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "+2: Add two mana in any combination of colors." (CR 106.1b): two choices of the five colors, which may be the same.
fn two_mana(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for color in choose_colors(g, item.controller, item.object, ColorSet(0b11111), 2)? {
        g.add_mana(item.controller, color.mana(), 1);
    }
    Ok(())
}

/// "+1: Exile the top five cards of your library. Until the end of your next turn, you may cast an instant or sorcery spell from among
/// those exiled cards." One spell of them all: the permissions are one, used up by the first cast. The spell a card would be cast as is
/// judged (CR 601.3e), so an Adventure's half counts.
fn exile_five_cast_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let top = top_of_library(g, you, 5);
    let exiled: Vec<ObjectId> = g.exile_all(&top).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    let Some(&first) = exiled.first() else { return Ok(()) };
    let those_cards = Linked { object: first, ..g.linked(item) };
    g.link_exiled(&exiled, those_cards);
    let grant = PlayGrant { expiry: Expiry::EndOfYourNextTurn, spells: SpellsAllowed::InstantOrSorcery, ..PlayGrant::CAST };
    g.allow_play_exiled_with(those_cards, you, grant, true);
    Ok(())
}

fn x_to_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, u32::from(item.x));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_instant_or_sorcery),
            copy::copy_the_cast_spell,
            "Whenever you cast an instant or sorcery spell, copy it. You may choose new targets for the copy. This ability triggers only once each turn.",
        )
        .triggers_each_turn(1),
        ability(loyalty(2), two_mana, "+2: Add two mana in any combination of colors.").produces_mana(),
        ability(
            loyalty(1),
            exile_five_cast_one,
            "+1: Exile the top five cards of your library. Until the end of your next turn, you may cast an instant or sorcery spell from among those exiled cards.",
        ),
        ability(loyalty_minus_x(), x_to_each_target, "\u{2212}X: Chandra deals X damage to each of up to two targets.").targets(&[targets::ANY.between(0, 2)]),
    ],
    ..oracle::CHANDRA_HOPES_BEACON
};
