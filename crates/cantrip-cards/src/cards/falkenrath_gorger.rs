use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Each Vampire creature card you own that isn't on the battlefield" (CR 108.3, 702.35a): a card, no token, of this creature's
/// controller, as it is where it is. The word Vampire is read through this card's text (CR 612.2).
fn vampire_creature_card_you_own(q: &dyn Query, me: &Asker, card: ObjectId) -> bool {
    let obj = q.obj(card);
    let chars = q.chars(card);
    obj.owner == me.controller
        && obj.is_card()
        && !obj.zone.is(ZoneKind::Battlefield)
        && chars.is(CardType::Creature)
        && chars.has_subtype(q.words(me.source).subtype(Subtype::Vampire))
}

/// "The madness cost is equal to its mana cost" (CR 202.1, 118.6): a card without one has a madness cost that can't be paid.
fn its_mana_cost(q: &dyn Query, card: CardId) -> Option<ManaCost> {
    let def = q.card(card);
    def.has_cost.then_some(def.cost)
}

pub static CARD: CardDef = CardDef {
    granted_madness: &[GrantedMadness { text: "Falkenrath Gorger's madness: its mana cost", has: vampire_creature_card_you_own, cost: its_mana_cost }],
    ..oracle::FALKENRATH_GORGER
};
