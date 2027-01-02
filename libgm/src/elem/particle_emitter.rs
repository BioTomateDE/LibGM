use crate::elem::GMElement;
use crate::elem::sprite::Sprite;
use crate::gm_enum::gm_enum;
use crate::wad::GMRef;
use crate::wad::chunk::gm_resource_list_chunk;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;
use crate::wad::version::GMVersion;
// SPDX-License-Identifier: GPL-3.0-only
use crate::{log, prelude::*};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParticleEmitters {
    pub elems: Vec<ParticleEmitter>,
}

gm_resource_list_chunk!(PSEM, ParticleEmitters, ParticleEmitter);
impl crate::elem::GMResourceByID for ParticleEmitter {}

impl GMElement for ParticleEmitters {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        reader.align(4)?;
        reader.read_gms2_chunk_version("PSEM Version")?;
        let elems: Vec<ParticleEmitter> = reader.read_pointer_list()?;
        Ok(Self { elems })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.align(4);
        writer.write_u32(1); // PSEM Version
        writer.write_pointer_list(&self.elems)?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParticleEmitter {
    pub name: GMRef<String>,
    pub enabled: bool,
    pub mode: EmitMode,
    pub emit_count: u32,
    pub size_data_etc: ParticleEmitterVerData,
    pub distribution: EmitterDistribution,
    pub shape: EmitterShape,
    pub region_x: f32,
    pub region_y: f32,
    pub region_w: f32,
    pub region_h: f32,
    pub rotation: f32,
    pub sprite: GMRef<Sprite>,
    pub texture: EmitterTexture,
    pub frame_index: f32,
    pub data_2023_4: Option<ParticleEmitterData2023_4>,
    pub start_color: u32,
    pub mid_color: u32,
    pub end_color: u32,
    pub additive_blend: bool,
    pub lifetime_min: f32,
    pub lifetime_max: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub speed_min: f32,
    pub speed_max: f32,
    pub speed_increase: f32,
    pub speed_wiggle: f32,
    pub gravity_force: f32,
    pub gravity_direction: f32,
    pub direction_min: f32,
    pub direction_max: f32,
    pub direction_increase: f32,
    pub direction_wiggle: f32,
    pub orientation_min: f32,
    pub orientation_max: f32,
    pub orientation_increase: f32,
    pub orientation_wiggle: f32,
    pub orientation_relative: bool,
    pub spawn_on_death: GMRef<Self>,
    pub spawn_on_death_count: u32,
    pub spawn_on_update: GMRef<Self>,
    pub spawn_on_update_count: u32,
}

impl GMNamedElement for ParticleEmitter {
    fn name_ref(&self) -> GMRef<String> {
        self.name
    }
}

impl GMElement for ParticleEmitter {
    #[allow(clippy::too_many_lines)]
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let name: GMRef<String> = reader.read_gm_string()?;
        // TODO: verify that this lts branching is correct
        let enabled: bool =
            if reader.version >= GMVersion::GM2023_6 || reader.version == GMVersion::Lts2022_0_3 {
                reader.read_bool32()?
            } else {
                true
            };
        let mode: EmitMode = reader.read_enum()?;

        let emit_count: u32;
        let data_2023_8: Option<ParticleEmitterData2023_8> = if reader.version
            >= GMVersion::GM2023_8
        {
            let count = reader.read_f32()?;
            emit_count = count as u32;
            #[expect(clippy::float_cmp, clippy::cast_precision_loss)]
            if reader.options.strict && count != emit_count as f32 {
                bail!("Emit count {count} is stored as a float but invalid as a natural number");
            }

            let emit_relative = reader.read_bool32()?;
            reader.assert_bool(emit_relative, false, "Emit Relative")?;
            let delay_min = reader.read_f32()?;
            let delay_max = reader.read_f32()?;
            let delay_unit: TimeUnit = reader.read_enum()?;
            let interval_min = reader.read_f32()?;
            let interval_max = reader.read_f32()?;
            let interval_unit: TimeUnit = reader.read_enum()?;

            Some(ParticleEmitterData2023_8 {
                emit_relative,
                delay_min,
                delay_max,
                delay_unit,
                interval_min,
                interval_max,
                interval_unit,
                ..garbage() // will be populated later
            })
        } else {
            emit_count = reader.read_u32()?;
            None
        };

        let distribution: EmitterDistribution = reader.read_enum()?;
        let shape: EmitterShape = reader.read_enum()?;
        let region_x = reader.read_f32()?;
        let region_y = reader.read_f32()?;
        let region_w = reader.read_f32()?;
        let region_h = reader.read_f32()?;
        let rotation = reader.read_f32()?;
        let sprite: GMRef<Sprite> = reader.read_resource_by_id()?;
        let texture: EmitterTexture = reader.read_enum()?;
        let frame_index = reader.read_f32()?;
        let data_2023_4: Option<ParticleEmitterData2023_4> =
            reader.deserialize_if_version(GMVersion::GM2023_4)?;
        let start_color = reader.read_u32()?;
        let mid_color = reader.read_u32()?;
        let end_color = reader.read_u32()?;
        let additive_blend = reader.read_bool32()?;
        let lifetime_min = reader.read_f32()?;
        let lifetime_max = reader.read_f32()?;
        let scale_x = reader.read_f32()?;
        let scale_y = reader.read_f32()?;

        let size_data_etc: ParticleEmitterVerData = if reader.version >= GMVersion::GM2023_8 {
            let mut data = data_2023_8.unwrap();
            data.size_min_x = reader.read_f32()?;
            data.size_max_x = reader.read_f32()?;
            data.size_min_y = reader.read_f32()?;
            data.size_max_y = reader.read_f32()?;
            data.size_increase_x = reader.read_f32()?;
            data.size_increase_y = reader.read_f32()?;
            data.size_wiggle_x = reader.read_f32()?;
            data.size_wiggle_y = reader.read_f32()?;
            ParticleEmitterVerData::Post2023_8(data)
        } else {
            let size_min = reader.read_f32()?;
            let size_max = reader.read_f32()?;
            let size_increase = reader.read_f32()?;
            let size_wiggle = reader.read_f32()?;
            let data =
                ParticleEmitterDataPre2023_8 { size_min, size_max, size_increase, size_wiggle };
            ParticleEmitterVerData::Pre2023_8(data)
        };

        let speed_min = reader.read_f32()?;
        let speed_max = reader.read_f32()?;
        let speed_increase = reader.read_f32()?;
        let speed_wiggle = reader.read_f32()?;
        let gravity_force = reader.read_f32()?;
        let gravity_direction = reader.read_f32()?;
        let direction_min = reader.read_f32()?;
        let direction_max = reader.read_f32()?;
        let direction_increase = reader.read_f32()?;
        let direction_wiggle = reader.read_f32()?;
        let orientation_min = reader.read_f32()?;
        let orientation_max = reader.read_f32()?;
        let orientation_increase = reader.read_f32()?;
        let orientation_wiggle = reader.read_f32()?;
        let orientation_relative = reader.read_bool32()?;

        let spawn_on_death: GMRef<Self> = reader.read_resource_by_id()?;
        let spawn_on_death_count = reader.read_u32()?;
        let spawn_on_update: GMRef<Self> = reader.read_resource_by_id()?;
        let spawn_on_update_count = reader.read_u32()?;

        Ok(Self {
            name,
            enabled,
            mode,
            emit_count,
            size_data_etc,
            distribution,
            shape,
            region_x,
            region_y,
            region_w,
            region_h,
            rotation,
            sprite,
            texture,
            frame_index,
            data_2023_4,
            start_color,
            mid_color,
            end_color,
            additive_blend,
            lifetime_min,
            lifetime_max,
            scale_x,
            scale_y,
            speed_min,
            speed_max,
            speed_increase,
            speed_wiggle,
            gravity_force,
            gravity_direction,
            direction_min,
            direction_max,
            direction_increase,
            direction_wiggle,
            orientation_min,
            orientation_max,
            orientation_increase,
            orientation_wiggle,
            orientation_relative,
            spawn_on_death,
            spawn_on_death_count,
            spawn_on_update,
            spawn_on_update_count,
        })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_gm_string(self.name)?;

        if writer.version() >= GMVersion::GM2023_6 || writer.version() == GMVersion::Lts2022_0_3 {
            writer.write_bool32(self.enabled);
        } else if !self.enabled {
            log::warn!("Cannot disable particle emitters before 2023.6");
        }

        writer.write_enum(self.mode);

        if writer.version() >= GMVersion::GM2023_8 {
            let ParticleEmitterVerData::Post2023_8(data) = &self.size_data_etc else {
                bail!("Expected >= 2023.8 data, got < 2023.8 data");
            };

            // Lmao, even clippy says storing natural numbers as floats is dumb.
            // What am I supposed to do, though? I'm just the janitor.
            #[allow(clippy::cast_precision_loss)]
            writer.write_f32(self.emit_count as f32);

            writer.write_bool32(data.emit_relative);
            writer.write_f32(data.delay_min);
            writer.write_f32(data.delay_max);
            writer.write_enum(data.delay_unit);
            writer.write_f32(data.interval_min);
            writer.write_f32(data.interval_max);
            writer.write_enum(data.interval_unit);
        } else {
            writer.write_u32(self.emit_count);
        }

        writer.write_enum(self.distribution);
        writer.write_enum(self.shape);
        writer.write_f32(self.region_x);
        writer.write_f32(self.region_y);
        writer.write_f32(self.region_w);
        writer.write_f32(self.region_h);
        writer.write_f32(self.rotation);
        writer.write_resource_id(self.sprite);
        writer.write_enum(self.texture);
        writer.write_f32(self.frame_index);
        writer.write_if_ver(&self.data_2023_4, "2023.4 data", GMVersion::GM2023_4)?;
        writer.write_u32(self.start_color);
        writer.write_u32(self.mid_color);
        writer.write_u32(self.end_color);
        writer.write_bool32(self.additive_blend);
        writer.write_f32(self.lifetime_min);
        writer.write_f32(self.lifetime_max);
        writer.write_f32(self.scale_x);
        writer.write_f32(self.scale_y);
        if writer.version() >= GMVersion::GM2023_8 {
            let ParticleEmitterVerData::Post2023_8(data) = &self.size_data_etc else {
                bail!("Expected >= 2023.8 data, got < 2023.8 data");
            };
            writer.write_f32(data.size_min_x);
            writer.write_f32(data.size_max_x);
            writer.write_f32(data.size_min_y);
            writer.write_f32(data.size_max_y);
            writer.write_f32(data.size_increase_x);
            writer.write_f32(data.size_increase_y);
            writer.write_f32(data.size_wiggle_x);
            writer.write_f32(data.size_wiggle_y);
        } else {
            let ParticleEmitterVerData::Pre2023_8(data) = &self.size_data_etc else {
                bail!("Expected < 2023.8 data, got >= 2023.8 data");
            };
            writer.write_f32(data.size_min);
            writer.write_f32(data.size_max);
            writer.write_f32(data.size_increase);
            writer.write_f32(data.size_wiggle);
        }
        writer.write_f32(self.speed_min);
        writer.write_f32(self.speed_max);
        writer.write_f32(self.speed_increase);
        writer.write_f32(self.speed_wiggle);
        writer.write_f32(self.gravity_force);
        writer.write_f32(self.gravity_direction);
        writer.write_f32(self.direction_min);
        writer.write_f32(self.direction_max);
        writer.write_f32(self.direction_increase);
        writer.write_f32(self.direction_wiggle);
        writer.write_f32(self.orientation_min);
        writer.write_f32(self.orientation_max);
        writer.write_f32(self.orientation_increase);
        writer.write_f32(self.orientation_wiggle);
        writer.write_bool32(self.orientation_relative);
        writer.write_resource_id(self.spawn_on_death);
        writer.write_u32(self.spawn_on_death_count);
        writer.write_resource_id(self.spawn_on_update);
        writer.write_u32(self.spawn_on_update_count);
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParticleEmitterData2023_4 {
    pub animate: bool,
    pub stretch: bool,
    pub is_random: bool,
}

impl GMElement for ParticleEmitterData2023_4 {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let animate = reader.read_bool32()?;
        let stretch = reader.read_bool32()?;
        let is_random = reader.read_bool32()?;
        Ok(Self { animate, stretch, is_random })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_bool32(self.animate);
        writer.write_bool32(self.stretch);
        writer.write_bool32(self.is_random);
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ParticleEmitterVerData {
    Pre2023_8(ParticleEmitterDataPre2023_8),
    Post2023_8(ParticleEmitterData2023_8),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParticleEmitterData2023_8 {
    pub emit_relative: bool,
    pub delay_min: f32,
    pub delay_max: f32,
    pub delay_unit: TimeUnit,
    pub interval_min: f32,
    pub interval_max: f32,
    pub interval_unit: TimeUnit,
    pub size_min_x: f32,
    pub size_max_x: f32,
    pub size_min_y: f32,
    pub size_max_y: f32,
    pub size_increase_x: f32,
    pub size_increase_y: f32,
    pub size_wiggle_x: f32,
    pub size_wiggle_y: f32,
}

const fn garbage() -> ParticleEmitterData2023_8 {
    ParticleEmitterData2023_8 {
        emit_relative: false,
        delay_min: 0.0,
        delay_max: 0.0,
        delay_unit: TimeUnit::Frames,
        interval_min: 0.0,
        interval_max: 0.0,
        interval_unit: TimeUnit::Frames,
        size_min_x: 0.0,
        size_max_x: 0.0,
        size_min_y: 0.0,
        size_max_y: 0.0,
        size_increase_x: 0.0,
        size_increase_y: 0.0,
        size_wiggle_x: 0.0,
        size_wiggle_y: 0.0,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParticleEmitterDataPre2023_8 {
    pub size_min: f32,
    pub size_max: f32,
    pub size_increase: f32,
    pub size_wiggle: f32,
}

gm_enum!(EmitMode {
    Stream = 0,
    Burst = 1,
});

gm_enum!(TimeUnit {
    Seconds = 0,
    Frames = 1,
});

gm_enum!(EmitterDistribution {
    Linear = 0,
    Gaussian = 1,
    InverseGaussian = 2,
});

gm_enum!(EmitterShape {
    Rectangle = 0,
    Ellipse = 1,
    Diamond = 2,
    Line = 3,
});

gm_enum!(EmitterTexture {
    None = -1,
    Pixel = 0,
    Disk = 1,
    Square = 2,
    Line = 3,
    Star = 4,
    Circle = 5,
    Ring = 6,
    Sphere = 7,
    Flare = 8,
    Spark = 9,
    Explosion = 10,
    Cloud = 11,
    Smoke = 12,
    Snow = 13,
});
