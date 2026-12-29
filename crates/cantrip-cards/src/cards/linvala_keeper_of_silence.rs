use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Activated abilities of creatures your opponents control can't be activated." (CR 602.5, 109.2, 109.5): a creature
/// permanent on the battlefield an opponent of this one's controller controls; a mana ability is an activated ability too
/// (CR 605.1a), a card in another zone is not a creature on the battlefield (the rulings).
fn opposing_creatures_cant_activate(q: &dyn Query, asker: &Asker, _: PlayerId, source: ObjectId, _: &ActivatedDef) -> bool {
    !(q.is_on_battlefield(source) && q.chars(source).is(CardType::Creature) && q.controller(source) != asker.controller)
}

pub static CARD: CardDef = CardDef { activation_rules: &[opposing_creatures_cant_activate], ..oracle::LINVALA_KEEPER_OF_SILENCE };
