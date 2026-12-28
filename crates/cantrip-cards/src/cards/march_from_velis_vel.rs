use cantrip_api::*;
use cantrip_mechanics::{flashback, targets};
use cantrip_oracle as oracle;

/// "Choose a nonbasic land type" (CR 608.2d, 205.3i): any land type but the five basic ones, as the spell resolves.
/// "Each land you control of that type becomes a copy of target creature you control until end of turn and gains haste until end of
/// turn" (CR 707.2, 611.2c): the lands of the type as this resolves. The haste is no part of the copy.
fn lands_become_copies_with_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    let choices = Subtype::ALL.iter().copied().filter(|t| t.card_types().has(CardType::Land) && t.basic_mana().is_none()).collect();
    let question = RequestKind::ChooseSubtype { source: item.object, choices, purpose: WordUse::Chosen };
    let Answer::Subtype(chosen) = g.ask(you, question)? else { return Ok(()) };
    let lands: Vec<ObjectId> =
        g.permanents_of(you).into_iter().filter(|&id| g.chars(id).is(CardType::Land) && g.chars(id).has_subtype(chosen)).collect();
    let values = g.copiable_values(creature);
    instruction(g, |g| {
        for land in lands {
            g.become_copy(item.object, land, values, values, Duration::EndOfTurn);
            g.add_effect(item.object, land, EffectKind::AddKeywords(Keywords::of(&[Keyword::Haste])), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], lands_become_copies_with_haste),
    ways: &[flashback::way(cost("{4}{U}"), "Flashback {4}{U}")],
    ..oracle::MARCH_FROM_VELIS_VEL
};
