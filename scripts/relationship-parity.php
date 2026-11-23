<?php

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Database\Eloquent\Relations\HasManyThrough;
use Illuminate\Database\Eloquent\Relations\HasOne;
use Illuminate\Database\Eloquent\Relations\HasOneThrough;
use Illuminate\Database\Eloquent\Relations\MorphMany;
use Illuminate\Database\Eloquent\Relations\MorphOne;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use Illuminate\Database\Eloquent\Relations\MorphToMany;
use Illuminate\Database\Eloquent\Relations\Relation;
use Illuminate\Database\Eloquent\SoftDeletes;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Http\Request;
use Spatie\QueryBuilder\AllowedInclude;
use Spatie\QueryBuilder\QueryBuilder;

class AggregateOwner extends Model
{
    use SoftDeletes;

    protected $table = 'owners';
    public $timestamps = false;

    public function children(): HasMany
    {
        return $this->hasMany(AggregateChild::class, 'owner_id');
    }

    public function firstChild(): HasOne
    {
        return $this->hasOne(AggregateChild::class, 'owner_id');
    }

    public function manager(): BelongsTo
    {
        return $this->belongsTo(self::class, 'manager_id');
    }

    public function reports(): HasMany
    {
        return $this->hasMany(self::class, 'manager_id');
    }

    public function leaves(): HasManyThrough
    {
        return $this->hasManyThrough(AggregateLeaf::class, AggregateChild::class, 'owner_id', 'child_id');
    }

    public function firstLeaf(): HasOneThrough
    {
        return $this->hasOneThrough(AggregateLeaf::class, AggregateChild::class, 'owner_id', 'child_id');
    }

    public function badges(): MorphMany
    {
        return $this->morphMany(AggregateBadge::class, 'owner');
    }

    public function badge(): MorphOne
    {
        return $this->morphOne(AggregateBadge::class, 'owner');
    }

    public function labels(): BelongsToMany
    {
        return $this->belongsToMany(AggregateLabel::class, 'label_owner', 'owner_id', 'label_id');
    }

    public function morphLabels(): MorphToMany
    {
        return $this->morphToMany(AggregateLabel::class, 'owner', 'label_owner', 'owner_id', 'label_id');
    }
}

class AggregateChild extends Model
{
    use SoftDeletes;

    protected $table = 'children';
    public $timestamps = false;
}

class AggregateLeaf extends Model
{
    protected $table = 'leaves';
    public $timestamps = false;
}

class AggregateBadge extends Model
{
    protected $table = 'badges';
    public $timestamps = false;

    public function owner(): MorphTo
    {
        return $this->morphTo();
    }
}

class AggregateLabel extends Model
{
    use SoftDeletes;

    protected $table = 'labels';
    public $timestamps = false;

    public function owners(): MorphToMany
    {
        return $this->morphedByMany(AggregateOwner::class, 'owner', 'label_owner', 'label_id', 'owner_id');
    }
}

Relation::enforceMorphMap(['owner' => AggregateOwner::class, 'child' => AggregateChild::class]);
$path = __DIR__.'/../tests/fixtures/relationships.json';
$fixture = json_decode(file_get_contents($path), true, flags: JSON_THROW_ON_ERROR);
foreach ($fixture['tables'] as $name => $definition) {
    $schema->create($name, function (Blueprint $table) use ($definition) {
        $table->increments('id');
        foreach ($definition['columns'] as $column => $type) {
            $table->{$type}($column)->nullable();
        }
    });
    $database->table($name)->insert($definition['rows']);
}
$aggregates = [];
$limits = [];
foreach ([AggregateOwner::class => ['children', 'firstChild', 'manager', 'reports', 'leaves', 'firstLeaf', 'badges', 'badge', 'labels', 'morphLabels'], AggregateLabel::class => ['owners']] as $model => $relations) {
    foreach ($relations as $relation) {
        $columns = match ($relation) {
            'labels' => ['score', 'labels.score', 'label_owner.id'],
            'leaves' => ['score', 'leaves.score'],
            default => ['score'],
        };
        foreach ($columns as $column) {
            foreach ([false, true] as $constrained) {
                $constraint = $constrained ? fn ($query) => $query->where($query->qualifyColumn('score'), '>', 5)->orderByDesc($query->qualifyColumn('score')) : null;
                $includes = [
                    AllowedInclude::count('count', $relation, $constraint),
                    AllowedInclude::exists('exists', $relation, $constraint),
                    AllowedInclude::min('min', $relation, $column, constraint: $constraint),
                    AllowedInclude::max('max', $relation, $column, constraint: $constraint),
                    AllowedInclude::sum('sum', $relation, $column, constraint: $constraint),
                    AllowedInclude::avg('avg', $relation, $column, constraint: $constraint),
                ];
                $rows = QueryBuilder::for($model, Request::create('/?include=count,exists,min,max,sum,avg&fields=id'))
                    ->allowedFields('id')->allowedIncludes(...$includes)->orderBy('id')->get()->toArray();
                $aggregates[] = ['table' => (new $model)->getTable(), 'relation' => $relation, 'column' => $column, 'constrained' => $constrained, 'expected' => $rows];
            }
        }
        if (in_array($relation, ['firstChild', 'manager', 'firstLeaf', 'badge'], true)) {
            continue;
        }
        foreach ([[0, 1], [1, 1], [0, 0]] as [$offset, $limit]) {
            $rows = QueryBuilder::for($model, Request::create('/?include='.$relation))
                ->allowedIncludes(AllowedInclude::callback($relation, function ($query) use ($offset, $limit) {
                    $query->orderByDesc($query->getModel()->qualifyColumn('score'))->orderByDesc($query->getModel()->qualifyColumn('id'))->offset($offset);
                    if ($limit !== null) {
                        $query->limit($limit);
                    }
                }))->orderBy('id')->get();
            $limits[] = [
                'table' => (new $model)->getTable(), 'relation' => $relation, 'offset' => $offset, 'limit' => $limit,
                'expected' => $rows->map(fn ($row) => ['id' => $row->id, 'related' => collect($row->{$relation} instanceof Model ? [$row->{$relation}] : ($row->{$relation} ?? []))->pluck('id')->all()])->all(),
            ];
        }
    }
}
if (($argv[2] ?? '') === '--update') {
    $fixture['aggregates'] = $aggregates;
    $fixture['limits'] = $limits;
    file_put_contents($path, json_encode($fixture, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR | JSON_PRESERVE_ZERO_FRACTION)."\n");
} elseif ($fixture['aggregates'] != $aggregates || $fixture['limits'] != $limits) {
    throw new RuntimeException('Relationship parity fixture mismatch.');
}
echo count($aggregates)." PHP relationship aggregate fixtures and ".count($limits)." eager-limit fixtures passed.\n";
