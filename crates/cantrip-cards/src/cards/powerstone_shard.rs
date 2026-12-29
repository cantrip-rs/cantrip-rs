use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {C} for each artifact you control named Powerstone Shard." (CR 605.1a, 106.4, 201.2): one colourless mana for each
/// artifact its controller controls with that name, read through the layers as the ability resolves; the source counts too,
/// and none is added when there is none.
fn add_c_for_each_powerstone_shard_you_control(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let shards = g
        .permanents_of(asker.controller)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Artifact) && chars.is_named("Powerstone Shard")
        })
        .count();
    g.add_mana(asker.controller, Mana::C, shards as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_by(add_c_for_each_powerstone_shard_you_control),
        "{T}: Add {C} for each artifact you control named Powerstone Shard.",
    )],
    ..oracle::POWERSTONE_SHARD
};
