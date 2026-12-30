use cantrip_api::*;
use cantrip_mechanics::triggers::subtype_you_control_deal_combat_damage_to_player;
use cantrip_mechanics::{goad, lands};
use cantrip_oracle as oracle;

/// The 4/2 red Pirate creature token with "This token can't block." (CR 111.1, 509.1b).
static PIRATE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::CantBlock]),
    text: "This token can't block.",
    ..token!(Pirate)
};

/// "That player creates a 4/2 red Pirate creature token with "This token can't block." The token is goaded for the rest of the
/// game." (CR 111.2, 701.15a, 608.2c): the player dealt the damage creates and so controls it, and the ability's controller
/// goads it, whoever controls it later. More than one token made (a doubler) are all goaded.
fn that_player_creates_a_goaded_pirate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let pirate = g.card_id(&PIRATE);
    let pirates = g.create_tokens_worded(&[(pirate, player)], false, None, g.words(item.object))?;
    g.end_sentence();
    instruction(g, |g| {
        for pirate in pirates {
            goad::goad_for(g, item, pirate, Duration::Indefinite);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Faerie) }>),
        that_player_creates_a_goaded_pirate,
        "Whenever one or more Faeries you control deal combat damage to a player, that player creates a 4/2 red Pirate creature token with \"This token can't block.\" The token is goaded for the rest of the game.",
    )
    .sums_per_subject()],
    ..oracle::NETTLING_NUISANCE
};

pub static EXTRA: &[&CardDef] = &[&PIRATE];
