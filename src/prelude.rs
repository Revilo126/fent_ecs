//! Contains most objects for a normal program using fent_ecs.
//!
//! They are still accessible through their respective 'use' statements.

pub use fent_derive::{Component, Event, Message, Resource, SystemParam};

pub use crate::{
    component::{
        bundle::Bundle,
        identification::{ComponentId, ResourceId, component_id, resource_id},
        resource::Resources,
        storage::{ComponentStorage, Components, sparse_set::SparseStorage, vec::VecStorage},
    },
    entity::{Entities, Entity},
    event::{
        Event, Events,
        function_handlers::EventHandlerFunction,
        handlers::{EventHandler, IntoEventHandler},
        identification::EventId,
    },
    message::Messages,
    schedule::Schedule,
    system::{
        IntoSystem, System,
        access::{Access, AccessError},
        chain_system::{ChainedSystem, IntoSystemTuple, SystemTuple},
        function_system::FunctionSystem,
        impl_param::{
            Local, Res, ResMut,
            command::Commands,
            messages::{MessageReader, MessageWriter},
            non_send::NonSendMarker,
            queries::{Query, QueryData, QueryFilter, ReadOnlyQueryData, With, Without},
        },
        meta::{SystemMeta, ThreadAccess},
        system_param::SystemParam,
    },
    world::{
        World, WorldId,
        change_detection::{ComponentTicks, Tick},
        unsafe_world_cell::UnsafeWorldCell,
    },
};
