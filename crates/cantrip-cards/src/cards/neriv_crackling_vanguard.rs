use cantrip_api::*;
use cantrip_mechanics::{library, tokens, triggers};
use cantrip_oracle as oracle;

/// "Exile a number of cards from the top of your library equal to the number of differently named tokens you control. During any
/// turn you attacked with a commander, you may play those cards" (CR 201.2a-b, 406.1, 601.3, 903.3): the tokens are counted as
/// this resolves. The cards stay playable for as long as they stay in exile, whether or not Neriv is still there, on this and
/// every later turn you declare a commander, anyone's, as an attacker.
fn exile_one_for_each_token_name(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let count = tokens::differently_named_tokens_you_control(g, you, None);
    let when = Some(PlayCondition::AttackedWithACommanderThisTurn);
    library::exile_top_may_play(g, you, count, you, PlayGrant { lands: true, when, ..PlayGrant::CAST });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::create_goblins::<2>, "When Neriv enters, create two 1/1 red Goblin creature tokens."),
        triggered(
            triggers::THIS_ATTACKS,
            exile_one_for_each_token_name,
            "Whenever Neriv attacks, exile a number of cards from the top of your library equal to the number of differently named tokens you control. During any turn you attacked with a commander, you may play those cards.",
        ),
    ],
    ..oracle::NERIV_CRACKLING_VANGUARD
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
