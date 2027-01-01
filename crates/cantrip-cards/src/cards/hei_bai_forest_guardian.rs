use cantrip_api::*;
use cantrip_mechanics::{effects, library, tokens, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Battlefield", "put it onto the battlefield?", "", "Put it onto the battlefield", "Leave it in your library");

/// "Reveal cards from the top of your library until you reveal a Shrine card. You may put that card onto the battlefield. Then
/// shuffle." (CR 701.20a, 701.24): Shrine is a word of the text (CR 612.2). With no Shrine card the whole library is revealed;
/// a declined card stays among the others and is shuffled with them.
fn find_a_shrine(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let shrine = g.words(item.object).subtype(Subtype::Shrine);
    let (found, _) = library::reveal_until(g, you, &|q, card| q.chars(card).has_subtype(shrine));
    if let Some(card) = found {
        if effects::ask_may_enter(g, you, item.object, &[(card, you)], Purpose::Ask(&ASK))? {
            g.put_onto_battlefield(card, you, false)?;
        }
    }
    g.end_sentence();
    g.shuffle(you);
    Ok(())
}

/// "For each legendary enchantment you control, create a 1/1 colorless Spirit creature token with ..." (CR 205.4a, 608.2h):
/// counted as the ability resolves; the Spirits' blocking rule is the token's own.
fn spirits_for_legendary_enchantments(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let enchantments = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Enchantment) && chars.supertypes.legendary
        })
        .count();
    tokens::create(g, item.controller, &tokens::SPIRIT, count_u32(enchantments))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            find_a_shrine,
            "When Hei Bai enters, reveal cards from the top of your library until you reveal a Shrine card. You may put that card onto the battlefield. Then shuffle.",
        ),
        ability(
            cost("{W}{U}{B}{R}{G}, {T}"),
            spirits_for_legendary_enchantments,
            "{W}{U}{B}{R}{G}, {T}: For each legendary enchantment you control, create a 1/1 colorless Spirit creature token with \"This token can't block or be blocked by non-Spirit creatures.\"",
        ),
    ],
    ..oracle::HEI_BAI_FOREST_GUARDIAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIRIT];
