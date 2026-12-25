use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::{THIS_ENTERS, THIS_LEAVES};
use cantrip_oracle as oracle;

/// A 0/1 black Serf creature token (CR 111.4, 205.3m).
pub static SERF: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(1),
    ..token!(Serf)
};

/// "When this creature enters, create three 0/1 black Serf creature tokens" (CR 111.1, 603.6a).
fn create_three_serfs(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SERF, 3)?;
    Ok(())
}

/// "When this creature leaves the battlefield, exile all Serf tokens" (CR 603.10a, 701.13a): every Serf token on the battlefield as the
/// trigger resolves, whoever controls it, the Autocrat already gone.
fn exile_all_serf_tokens(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let serf = g.words(item.object).subtype(Subtype::Serf);
    let serfs: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.obj(id).token && g.chars(id).has_subtype(serf))
        .collect();
    g.exile_all(&serfs);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, create_three_serfs, "When this creature enters, create three 0/1 black Serf creature tokens."),
        triggered(THIS_LEAVES, exile_all_serf_tokens, "When this creature leaves the battlefield, exile all Serf tokens."),
    ],
    ..oracle::SENGIR_AUTOCRAT
};

pub static EXTRA: &[&CardDef] = &[&SERF];
