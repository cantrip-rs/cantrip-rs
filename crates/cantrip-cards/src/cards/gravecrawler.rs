use cantrip_api::*;
use cantrip_mechanics::cast_from_your_graveyard;
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::you_control_a;
use cantrip_oracle as oracle;

/// "You may cast this card from your graveyard as long as you control a Zombie" (CR 601.3, 113.6e): this card, by its owner,
/// while a permanent that owner controls is a Zombie as the layers have it now, read through this card's words (CR 612.2).
/// It is asked as the cast is proposed, so losing the Zombie once the spell is cast changes nothing (the card's ruling).
fn while_you_control_a_zombie(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    cast_from_your_graveyard::this_card_by_its_owner(q, asker, card, player) && you_control_a::<{ lands::sub(Subtype::Zombie) }>(q, asker)
}

pub static CARD: CardDef = CardDef {
    // "This creature can't block." (CR 604.1, 509.1b)
    keywords: Keywords::of(&[Keyword::CantBlock]),
    exile_casts: &[ExileCast { allows: while_you_control_a_zombie, ..cast_from_your_graveyard::PERMISSION }],
    ..oracle::GRAVECRAWLER
};
