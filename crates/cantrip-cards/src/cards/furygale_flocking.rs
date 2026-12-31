use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, tokens};
use cantrip_oracle as oracle;

/// "For each opponent, create two 3/3 blue and red Elemental creature tokens with flying that attack that opponent this turn if
/// able. They gain haste until end of turn." (CR 111.1, 508.1d, 611.2a): two tokens for each opponent still in the game (CR
/// 800.4a), all in one creation. A token a replacement makes of or for one of them (CR 614.1a, Doubling Season) is that opponent's
/// too; one added to the whole event has no opponent to attack, but gains haste with the others.
fn create_elementals(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let card = g.card_id(&tokens::ELEMENTAL_3_3_BLUE_RED);
    let elemental = g.token_copy(card, item.object).unwrap_or(Copiable::of(card));
    let created = g.create_token_copies_for_each(&vec![(elemental, item.controller); 2 * opponents.len()])?;
    instruction(g, |g| {
        for (token, opponent) in created.iter().filter_map(|&(token, place)| Some((token, opponents[place? / 2]))) {
            g.add_effect(item.object, token, EffectKind::MustAttackAt(Target::Player(opponent)), Duration::EndOfTurn);
        }
    });
    g.end_sentence();
    instruction(g, |g| {
        for &(token, _) in &created {
            g.add_effect(item.object, token, EffectKind::AddKeywords(Keywords::of(&[Keyword::Haste])), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_elementals),
    own_cost_changes: &[cost_reduction::for_each_instant_and_sorcery_in_your_graveyard],
    ..oracle::FURYGALE_FLOCKING
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_3_3_BLUE_RED];
