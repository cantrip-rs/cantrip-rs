use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever you tap this creature for mana" (CR 106.12a): its controller activated a mana ability of it with {T} in its cost.
fn you_tap_this_for_mana(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::TappedForMana { permanent, player, .. } if *permanent == source && *player == q.controller(source) => Fired::about(Target::Object(*permanent)),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
        // It adds no mana, so it is no mana ability (CR 605.1b) and waits on the stack.
        triggered(
            when(EventMask::TAPPED_FOR_MANA, you_tap_this_for_mana),
            effects::damage_each_opponent_n::<1>,
            "Whenever you tap this creature for mana, it deals 1 damage to each opponent.",
        ),
    ],
    ..oracle::ZHUR_TAA_DRUID
};
