use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// "Mill four cards." (CR 701.17a): a sorcery with no target that puts the top four cards of its controller's library into that player's
/// graveyard. It mills only your library, and as an Adventure it is exiled on resolution (CR 716.3d).
pub static ENTROPIC_DECAY: CardDef = CardDef {
    spell: spell(&[], effects::you_mill::<4>),
    ..oracle::ENTROPIC_DECAY
};

/// "As long as there are four or more creature cards in your graveyard" (CR 604.1, 611.3a): only the source itself, and only while its
/// controller's graveyard holds four or more creature cards (never tokens, CR 111.7). Three is not enough, so the creature has neither
/// keyword until the fourth one arrives.
fn itself_with_four_creature_cards_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && statics::card_type_cards_in_your_graveyard(q, source, CardType::Creature) >= 4
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, itself_with_four_creature_cards_in_your_graveyard, statics::have_menace, "As long as there are four or more creature cards in your graveyard, this creature has menace."),
        static_ability(Layer::Ability, itself_with_four_creature_cards_in_your_graveyard, statics::have_deathtouch, "As long as there are four or more creature cards in your graveyard, this creature has deathtouch."),
    ],
    adventure: Some(&ENTROPIC_DECAY),
    ..oracle::GRAY_SLAAD
};

pub static EXTRA: &[&CardDef] = &[&ENTROPIC_DECAY];
