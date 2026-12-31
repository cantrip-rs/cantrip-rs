use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Humans you control gain hexproof and indestructible until end of turn." Every Human permanent its controller has as the
/// ability resolves, none that comes to be one later (the ruling; CR 611.2c, 702.11, 702.12). Jirina was sacrificed as the
/// cost, so she gains nothing.
fn humans_gain_hexproof_and_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let human = g.words(item.object).subtype(Subtype::Human);
    effects::permanents_you_control_where_gain(g, item, &[Keyword::Hexproof, Keyword::Indestructible], |g, id| g.chars(id).has_subtype(human));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::exile_first_target_players_graveyard, "When Jirina enters, exile target player's graveyard.")
            .targets(&[targets::PLAYER]),
        ability(SACRIFICE_THIS, humans_gain_hexproof_and_indestructible, "Sacrifice Jirina: Humans you control gain hexproof and indestructible until end of turn."),
    ],
    ..oracle::JIRINA_DAUNTLESS_GENERAL
};
