use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put target creature card from a graveyard onto the battlefield under your control. It gains indestructible. If it's your turn, scry 2."
/// (CR 110.2a, 611.2a, 701.22a): the indestructible has no duration, so it lasts as long as the creature stays on the battlefield
/// (ruling 2014-02-01).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = targets::object(&*g, item, 0) {
        let creature = g.put_onto_battlefield(card, item.controller, false)?;
        g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Indestructible])), Duration::Indefinite);
    }
    effects::scry_two_if_its_your_turn(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_CARD_IN_A_GRAVEYARD], effect), ..oracle::FATED_RETURN };
