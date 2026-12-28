use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Impossible Man becomes a copy of another target permanent until end of turn, except his name is Impossible Man" (CR 115.1, 707.2,
/// 707.9b): the copiable values of the permanent as this resolves (CR 608.2h), named Impossible Man. His own abilities are not among
/// them, so he has none of them while he is the copy. With the target gone nothing happens (CR 608.2b).
fn become_copy_of_another_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let copied = g.copiable_values(permanent);
    let values = copied.named("Impossible Man");
    g.become_copy(item.object, item.object, copied, values, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{U}"),
        become_copy_of_another_permanent,
        "{2}{U}: Impossible Man becomes a copy of another target permanent until end of turn, except his name is Impossible Man.",
    )
    .targets(&[targets::OTHER_PERMANENT])],
    ..oracle::IMPOSSIBLE_MAN
};
