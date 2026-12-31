use cantrip_api::*;
use cantrip_mechanics::bushido;
use cantrip_oracle as oracle;

/// "Creatures your opponents control attack each combat if able." (CR 508.1d): a rule of Fumiko's about those creatures and no
/// ability they have (CR 613.11), so one that has lost all its abilities must attack too.
fn your_opponents_creatures_attack_if_able(q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    q.controller(creature) != asker.controller
}

pub static CARD: CardDef = CardDef {
    abilities: &[bushido::counted(
        bushido::attacking_creatures,
        "Fumiko has bushido X, where X is the number of attacking creatures. (Whenever this creature blocks or becomes blocked, it gets +X/+X until end of turn.)",
    )],
    attack_requirements: &[your_opponents_creatures_attack_if_able],
    ..oracle::FUMIKO_THE_LOWBLOOD
};
