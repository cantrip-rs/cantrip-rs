use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create X 4/4 white Angel creature tokens with flying." (CR 111.1, 111.4): X of them as the spell resolves, under the caster's
/// control. Miracle {X}{W}{W} (CR 702.94a) is the core's, with X chosen as it is cast.
fn create_x_angels(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::WHITE_FLYING_ANGEL, item.x as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_x_angels),
    miracle: Some(mana("{X}{W}{W}")),
    ..oracle::ENTREAT_THE_ANGELS
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_ANGEL];
