use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{4}, {T}: Proliferate." Its controller proliferates (CR 701.34a): chooses any number of permanents and players
/// that have a counter, and each chosen gets another counter of each kind already there.
fn proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.proliferate(item.controller, item.object)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{4}").and(TAP), proliferate, "{4}, {T}: Proliferate."),
    ],
    ..oracle::KARNS_BASTION
};
