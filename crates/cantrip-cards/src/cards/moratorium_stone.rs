use cantrip_api::*;
use cantrip_mechanics::{effects, same_name, targets};
use cantrip_oracle as oracle;

/// "Target nonland card from a graveyard" (CR 115.1): a card in any player's graveyard that is not a land.
fn nonland_card_in_a_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CARD_IN_A_GRAVEYARD.filter)(q, asker, t) && matches!(t, Target::Object(id) if !q.chars(id).is(CardType::Land))
}

const NONLAND_CARD_IN_A_GRAVEYARD: TargetSpec = target(nonland_card_in_a_graveyard);

/// "Exile target nonland card from a graveyard, all other cards from graveyards with the same name as that card, and all
/// permanents with that name" (CR 201.2, 701.13a): every card in any graveyard and every permanent on the battlefield that shares
/// a name with the target as the ability resolves (CR 608.2h), exiled together with the target, as one event. A card with no name
/// shares it with nothing, not even itself (CR 201.2a), and is still exiled.
fn exile_it_and_everything_with_its_name(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut named = vec![card];
    for &player in &players {
        named.extend(g.state().graveyard_cards(player).filter(|&other| other != card && same_name(g, card, other)));
        named.extend(g.permanents_of(player).into_iter().filter(|&other| same_name(g, card, other)));
    }
    g.exile_all(&named);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}").and(TAP), effects::exile_first_target, "{2}, {T}: Exile target card from a graveyard.")
            .targets(&[targets::CARD_IN_A_GRAVEYARD]),
        ability(
            cost("{2}{W}{B}").and(TAP).and(SACRIFICE_THIS),
            exile_it_and_everything_with_its_name,
            "{2}{W}{B}, {T}, Sacrifice this artifact: Exile target nonland card from a graveyard, all other cards from graveyards with the same name as that card, and all permanents with that name.",
        )
        .targets(&[NONLAND_CARD_IN_A_GRAVEYARD]),
    ],
    ..oracle::MORATORIUM_STONE
};
