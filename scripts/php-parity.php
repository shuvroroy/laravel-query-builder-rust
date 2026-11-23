<?php

use Illuminate\Config\Repository;
use Illuminate\Container\Container;
use Illuminate\Database\Capsule\Manager;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\SoftDeletes;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Http\Request;
use Spatie\QueryBuilder\AllowedFilter;
use Spatie\QueryBuilder\AllowedInclude;
use Spatie\QueryBuilder\Enums\FilterOperator;
use Spatie\QueryBuilder\QueryBuilder;

$reference = $argv[1] ?? throw new InvalidArgumentException('Pass the PHP source checkout path.');
require $reference.'/vendor/autoload.php';

class ParityUser extends Model
{
    use SoftDeletes;

    protected $table = 'users';
    protected $guarded = [];
    protected $casts = ['active' => 'boolean', 'metadata' => 'array', 'deleted_at' => 'string'];
    public $timestamps = false;

    public function posts()
    {
        return $this->hasMany(ParityPost::class, 'user_id');
    }
}

class ParityPost extends Model
{
    use SoftDeletes;

    protected $table = 'posts';
    protected $guarded = [];
    protected $casts = ['deleted_at' => 'string'];
    public $timestamps = false;
}

$container = new Container;
Container::setInstance($container);
$container->instance('config', new Repository([
    'query-builder' => require $reference.'/config/query-builder.php',
]));
$database = new Manager($container);
$database->addConnection(['driver' => 'sqlite', 'database' => ':memory:']);
$database->setAsGlobal();
$database->bootEloquent();
$schema = $database->schema();
$schema->create('users', function (Blueprint $table) {
    $table->increments('id');
    $table->text('name');
    $table->text('full_name')->nullable();
    $table->integer('salary');
    $table->boolean('active');
    $table->text('deleted_at')->nullable();
    $table->json('metadata')->nullable();
});
$schema->create('posts', function (Blueprint $table) {
    $table->increments('id');
    $table->integer('user_id');
    $table->text('title');
    $table->integer('views');
    $table->text('deleted_at')->nullable();
});
$path = __DIR__.'/../tests/fixtures/parity.json';
$fixture = json_decode(file_get_contents($path), true, flags: JSON_THROW_ON_ERROR);
foreach ($fixture['users'] as $user) {
    ParityUser::create($user);
}
foreach ($fixture['posts'] as $post) {
    ParityPost::create($post);
}
foreach ($fixture['cases'] as &$case) {
    $result = QueryBuilder::for(ParityUser::class, Request::create('/?'.$case['query']))
        ->allowedFields('id', 'name', 'posts.id', 'posts.user_id', 'posts.title')
        ->allowedFilters(
            AllowedFilter::partial('name'),
            AllowedFilter::exact('id'),
            AllowedFilter::exact('active'),
            AllowedFilter::exact('alias', 'name'),
            AllowedFilter::exact('color', 'metadata->color'),
            AllowedFilter::beginsWith('prefix', 'name'),
            AllowedFilter::endsWith('suffix', 'name'),
            AllowedFilter::operator('salary', FilterOperator::DYNAMIC),
            AllowedFilter::partial('posts.title'),
            AllowedFilter::groupOr('q', [AllowedFilter::partial('name'), AllowedFilter::partial('full_name')]),
            AllowedFilter::trashed(),
        )
        ->allowedSorts('id', 'name', 'salary', 'metadata->color')
        ->defaultSort('id')
        ->allowedIncludes(
            'posts',
            AllowedInclude::min('postsViewsMin', 'posts', 'views'),
            AllowedInclude::max('postsViewsMax', 'posts', 'views'),
            AllowedInclude::sum('postsViewsSum', 'posts', 'views'),
            AllowedInclude::avg('postsViewsAvg', 'posts', 'views'),
        )
        ->get()->toArray();
    $actual = json_decode(json_encode($result, JSON_THROW_ON_ERROR | JSON_PRESERVE_ZERO_FRACTION), true, flags: JSON_THROW_ON_ERROR);
    if (($argv[2] ?? '') === '--update') {
        $case['expected'] = $actual;
        continue;
    }
    if ($actual != $case['expected']) {
        throw new RuntimeException('Mismatch for '.$case['query']);
    }
}
unset($case);
if (($argv[2] ?? '') === '--update') {
    file_put_contents($path, json_encode($fixture, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR | JSON_PRESERVE_ZERO_FRACTION)."\n");
}
echo count($fixture['cases'])." PHP parity fixtures passed.\n";

require __DIR__.'/relationship-parity.php';
