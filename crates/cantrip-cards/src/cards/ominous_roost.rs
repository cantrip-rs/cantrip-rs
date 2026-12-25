use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "create a 1/1 blue Bird creature token with flying and 'This token can block only creatures with flying.'" (CR 111.1,
/// 603.6a): the token is created under this enchantment's controller's control.
fn create_a_bird(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::BLUE_BIRD_1_1_CAN_BLOCK_ONLY_FLYERS, 1)?;
    Ok(())
}

/// "Whenever you cast a spell from your graveyard" (CR 601.2a, 603.2): a spell its controller cast from their graveyard
/// (a flashback cast counts). A spell cast from anywhere else does not fire it.
fn you_cast_a_spell_from_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.obj(*spell).cast_from == Some(ZoneKind::Graveyard) => {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            create_a_bird,
            "When this enchantment enters, create a 1/1 blue Bird creature token with flying and \"This token can block only creatures with flying.\"",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_spell_from_graveyard),
            create_a_bird,
            "Whenever you cast a spell from your graveyard, create a 1/1 blue Bird creature token with flying and \"This token can block only creatures with flying.\"",
        ),
    ],
    ..oracle::OMINOUS_ROOST
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLUE_BIRD_1_1_CAN_BLOCK_ONLY_FLYERS];
