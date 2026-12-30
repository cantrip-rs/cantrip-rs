use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

/// "{1}: This creature can't be regenerated this turn. Only your opponents may activate this ability." (CR 608.2, 611.2a).
fn creature_cant_be_regenerated_only(
    g: &mut dyn Game,
    item: &StackItem,
) -> Result<(), Suspend> {
    let objects_0 = Some(item.object).into_iter().collect::<Vec<ObjectId>>();
    instruction(
        g,
        |g| {
            for &object in &objects_0 {
                g.add_effect(
                    item.object,
                    object,
                    EffectKind::CantBeRegenerated,
                    Duration::EndOfTurn,
                );
            }
        },
    );
    Ok(())
}

/// "{1}: This creature can't be regenerated this turn. Only your opponents may activate this ability." (CR 602.2).
fn creature_cant_be_regenerated_only_activators(
    q: &dyn Query,
    asker: &Asker,
    player: PlayerId,
) -> bool {
    q.state().opponents(asker.controller).any(|opponent| opponent == player)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                cost("{1}"),
                creature_cant_be_regenerated_only,
                "{1}: This creature can't be regenerated this turn. Only your opponents may activate this ability.",
            )
            .activated_by(creature_cant_be_regenerated_only_activators),
    ],
    replacements: &[regenerate::THIS_IF_IT_WOULD_BE_DESTROYED],
    ..oracle::CLERGY_OF_THE_HOLY_NIMBUS
};
