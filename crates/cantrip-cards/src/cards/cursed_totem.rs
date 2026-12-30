use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Activated abilities of creatures can't be activated." Only a creature permanent on the battlefield is affected, whoever
/// controls it, mana abilities included; abilities of cards in other zones are not (CR 602.5, 109.2, 605.1a).
fn creatures_cant_activate(q: &dyn Query, _: &Asker, _: PlayerId, source: ObjectId, _: &ActivatedDef) -> bool {
    !q.is_on_battlefield(source) || !q.chars(source).is(CardType::Creature)
}

pub static CARD: CardDef = CardDef { activation_rules: &[creatures_cant_activate], ..oracle::CURSED_TOTEM };
