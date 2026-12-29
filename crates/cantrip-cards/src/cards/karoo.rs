use cantrip_api::*;
use cantrip_mechanics::{effects, lands, mana, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "An untapped Plains you control" (CR 110.5): the cost offers only the paying player's own permanents.
fn untapped_plains(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    !q.obj(id).tapped && targets::filters::land_type::<{ lands::sub(Subtype::Plains) }>(q, asker, id)
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        // "When this land enters, sacrifice it unless you return an untapped Plains you control to its owner's hand." (CR 118.12)
        triggered(
            THIS_ENTERS,
            |g, item| effects::sacrifice_this_unless_pay(g, item, Cost::return_to_hand(1, untapped_plains)),
            "When this land enters, sacrifice it unless you return an untapped Plains you control to its owner's hand.",
        ),
        mana_ability(TAP, add_each(&[Mana::C, Mana::W]), "{T}: Add {C}{W}."),
    ],
    ..oracle::KAROO
};
