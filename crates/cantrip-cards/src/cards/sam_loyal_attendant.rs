use cantrip_api::*;
use cantrip_mechanics::{lands, partner_with, tokens, triggers};
use cantrip_oracle as oracle;

/// "Activated abilities of Foods you control cost {1} less to activate" (CR 601.2f, 602.2b, 118.7a): any activated ability of a Food on
/// the battlefield under Sam's controller's control, token or not; generic mana only comes off. An ability a Food card has in another
/// zone is not one of a Food you control. The type is read through Sam's words (CR 612.2).
fn food_abilities_cost_one_less(q: &dyn Query, source: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Ability(food, ..) = costed else { return CostDelta::NONE };
    let of_yours = q.is_on_battlefield(food) && q.controller(food) == q.controller(source);
    if of_yours && q.chars(food).has_subtype(lands::word(q, source, lands::sub(Subtype::Food))) {
        CostDelta::less(1)
    } else {
        CostDelta::NONE
    }
}

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!("Frodo, Adventurous Hobbit", "Partner with Frodo, Adventurous Hobbit (When this creature enters, target player may put Frodo into their hand from their library, then shuffle.)"),
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            tokens::create_a_food_token,
            "At the beginning of combat on your turn, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")",
        ),
    ],
    cost_changes: &[food_abilities_cost_one_less],
    ..oracle::SAM_LOYAL_ATTENDANT
};
